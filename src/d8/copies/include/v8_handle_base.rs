// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-handle-base.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_message::Message;

impl IndirectHandleBase {
    // Returns the handler's "value" (direct or indirect pointer, depending on
    // whether direct local support is enabled).
    #[inline(always)]
    pub unsafe fn value_Message_1(this: *const Self) -> *mut Message {
        ValueHelper::SlotAsValue_Message_1_usize(*Self::slot_const(this))
    }
}
