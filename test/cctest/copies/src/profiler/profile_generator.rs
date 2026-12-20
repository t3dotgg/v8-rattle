// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profile-generator.h

use crate::include::v8_profiler::CpuProfileNode;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_SourcePositionTable;
use crate::src::logging::code_events::LogEventListener_CodeTag;
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryStorage, CodeEntry_kEmptyResourceName, LineAndColumn, code_entry_code_type,
};

impl CodeEntryStorage {
    #[inline]
    pub unsafe fn internal_Create_CodeTag_i8_array_ref_CodeTag_ref_i8_array_ref_540_1aa9e(
        args: LogEventListener_CodeTag,
        args_2: *const [i8; 4],
    ) -> *mut CodeEntry {
        let entry: *mut CodeEntry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2 as *const i8,
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                unique_ptr_SourcePositionTable::new_9c4c(std::ptr::null_mut::<rt::c_void>()),
                false,
                code_entry_code_type::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }
}
