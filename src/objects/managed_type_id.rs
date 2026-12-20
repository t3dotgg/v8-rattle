// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-type-id.h

use crate::include::v8_internal::ManagedTypeId;

#[inline]
pub unsafe fn to_string(type_id: ManagedTypeId) -> *const i8 {
    match type_id {
        ManagedTypeId::BackingStore => c"BackingStore".as_ptr(),
        ManagedTypeId::TestDeleteCounter => c"TestDeleteCounter".as_ptr(),
        ManagedTypeId::TestDeleteNative => c"TestDeleteNative".as_ptr(),
        ManagedTypeId::WasmStreaming => c"WasmStreaming".as_ptr(),
        ManagedTypeId::WasmFuncData => c"WasmFuncData".as_ptr(),
        ManagedTypeId::WasmManagedData => c"WasmManagedData".as_ptr(),
        ManagedTypeId::WasmNativeModule => c"WasmNativeModule".as_ptr(),
        ManagedTypeId::IcuBreakIteratorWithText => c"IcuBreakIteratorWithText".as_ptr(),
        ManagedTypeId::TemporalDuration => c"TemporalDuration".as_ptr(),
        ManagedTypeId::TemporalInstant => c"TemporalInstant".as_ptr(),
        ManagedTypeId::TemporalPlainDate => c"TemporalPlainDate".as_ptr(),
        ManagedTypeId::TemporalPlainTime => c"TemporalPlainTime".as_ptr(),
        ManagedTypeId::TemporalPlainDateTime => c"TemporalPlainDateTime".as_ptr(),
        ManagedTypeId::TemporalPlainYearMonth => c"TemporalPlainYearMonth".as_ptr(),
        ManagedTypeId::TemporalPlainMonthDay => c"TemporalPlainMonthDay".as_ptr(),
        ManagedTypeId::TemporalZonedDateTime => c"TemporalZonedDateTime".as_ptr(),
        ManagedTypeId::DisplayNamesInternal => c"DisplayNamesInternal".as_ptr(),
        ManagedTypeId::PluralRulesInternal => c"PluralRulesInternal".as_ptr(),
        ManagedTypeId::D8Worker => c"D8Worker".as_ptr(),
        ManagedTypeId::D8ModuleEmbedderData => c"D8ModuleEmbedderData".as_ptr(),
        ManagedTypeId::D8AsyncHooksWrap => c"D8AsyncHooksWrap".as_ptr(),
        ManagedTypeId::CodeCacheForTesting => c"CodeCacheForTesting".as_ptr(),
    }
}
