// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-type-id.h

use crate::include::v8_internal::{ManagedTypeId, managed_type_id};

#[inline]
pub unsafe fn ToString(type_id: ManagedTypeId) -> *const i8 {
    match type_id {
        managed_type_id::kBackingStore => return c"BackingStore".as_ptr(),
        managed_type_id::kTestDeleteCounter => return c"TestDeleteCounter".as_ptr(),
        managed_type_id::kTestDeleteNative => return c"TestDeleteNative".as_ptr(),
        managed_type_id::kWasmStreaming => return c"WasmStreaming".as_ptr(),
        managed_type_id::kWasmFuncData => return c"WasmFuncData".as_ptr(),
        managed_type_id::kWasmManagedData => return c"WasmManagedData".as_ptr(),
        managed_type_id::kWasmNativeModule => return c"WasmNativeModule".as_ptr(),
        managed_type_id::kIcuBreakIteratorWithText => return c"IcuBreakIteratorWithText".as_ptr(),
        managed_type_id::kTemporalDuration => return c"TemporalDuration".as_ptr(),
        managed_type_id::kTemporalInstant => return c"TemporalInstant".as_ptr(),
        managed_type_id::kTemporalPlainDate => return c"TemporalPlainDate".as_ptr(),
        managed_type_id::kTemporalPlainTime => return c"TemporalPlainTime".as_ptr(),
        managed_type_id::kTemporalPlainDateTime => return c"TemporalPlainDateTime".as_ptr(),
        managed_type_id::kTemporalPlainYearMonth => return c"TemporalPlainYearMonth".as_ptr(),
        managed_type_id::kTemporalPlainMonthDay => return c"TemporalPlainMonthDay".as_ptr(),
        managed_type_id::kTemporalZonedDateTime => return c"TemporalZonedDateTime".as_ptr(),
        managed_type_id::kDisplayNamesInternal => return c"DisplayNamesInternal".as_ptr(),
        managed_type_id::kPluralRulesInternal => return c"PluralRulesInternal".as_ptr(),
        managed_type_id::kD8Worker => return c"D8Worker".as_ptr(),
        managed_type_id::kD8ModuleEmbedderData => return c"D8ModuleEmbedderData".as_ptr(),
        managed_type_id::kD8AsyncHooksWrap => return c"D8AsyncHooksWrap".as_ptr(),
        managed_type_id::kCodeCacheForTesting => return c"CodeCacheForTesting".as_ptr(),
        _ => {}
    }
    rt::unreachable()
}
