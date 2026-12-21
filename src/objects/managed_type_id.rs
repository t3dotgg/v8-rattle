// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-type-id.h

use crate::include::v8_internal::ManagedTypeId;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn to_string(type_id: ManagedTypeId) -> Ptr<i8> {
    match type_id {
        ManagedTypeId::BackingStore => c"BackingStore".p(),
        ManagedTypeId::TestDeleteCounter => c"TestDeleteCounter".p(),
        ManagedTypeId::TestDeleteNative => c"TestDeleteNative".p(),
        ManagedTypeId::WasmStreaming => c"WasmStreaming".p(),
        ManagedTypeId::WasmFuncData => c"WasmFuncData".p(),
        ManagedTypeId::WasmManagedData => c"WasmManagedData".p(),
        ManagedTypeId::WasmNativeModule => c"WasmNativeModule".p(),
        ManagedTypeId::IcuBreakIteratorWithText => c"IcuBreakIteratorWithText".p(),
        ManagedTypeId::TemporalDuration => c"TemporalDuration".p(),
        ManagedTypeId::TemporalInstant => c"TemporalInstant".p(),
        ManagedTypeId::TemporalPlainDate => c"TemporalPlainDate".p(),
        ManagedTypeId::TemporalPlainTime => c"TemporalPlainTime".p(),
        ManagedTypeId::TemporalPlainDateTime => c"TemporalPlainDateTime".p(),
        ManagedTypeId::TemporalPlainYearMonth => c"TemporalPlainYearMonth".p(),
        ManagedTypeId::TemporalPlainMonthDay => c"TemporalPlainMonthDay".p(),
        ManagedTypeId::TemporalZonedDateTime => c"TemporalZonedDateTime".p(),
        ManagedTypeId::DisplayNamesInternal => c"DisplayNamesInternal".p(),
        ManagedTypeId::PluralRulesInternal => c"PluralRulesInternal".p(),
        ManagedTypeId::D8Worker => c"D8Worker".p(),
        ManagedTypeId::D8ModuleEmbedderData => c"D8ModuleEmbedderData".p(),
        ManagedTypeId::D8AsyncHooksWrap => c"D8AsyncHooksWrap".p(),
        ManagedTypeId::CodeCacheForTesting => c"CodeCacheForTesting".p(),
    }
}
