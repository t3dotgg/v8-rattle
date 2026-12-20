// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_local_handle::{EscapableHandleScope, EscapableHandleScopeBase, v8_Local_Script_c65f6};

impl EscapableHandleScope {
    #[inline(always)]
    pub unsafe fn Escape_Script(this: *mut Self, mut value: v8_Local_Script_c65f6) -> v8_Local_Script_c65f6 {
        if value.base.base.IsEmpty() {
            return value;
        }
        v8_Local_Script_c65f6::FromSlot(EscapableHandleScopeBase::EscapeSlot(
            this as *mut EscapableHandleScopeBase,
            *IndirectHandleBase::slot(&raw mut value.base.base),
        ))
    }
}
