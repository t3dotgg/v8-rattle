// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/local-logger.cc, src/logging/local-logger.h

use crate::include::v8_callbacks::JitCodeEvent_CodeType;
use crate::src::common::globals::ScriptEventType;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::map::Map;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

impl LocalLogger {
    /// TODO(leszeks): Add support for logging from off-thread.
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).v8_file_logger_ = Isolate::v8_file_logger(isolate);
        (*this).is_logging_ = V8FileLogger::is_logging((*this).v8_file_logger_);
        (*this).is_listening_to_code_events_ = V8FileLogger::is_listening_to_code_events((*this).v8_file_logger_);
    }

    pub unsafe fn ScriptDetails(this: *mut Self, script: internal_Tagged_c3d49<Script, Tagged_HeapObject>) {
        V8FileLogger::ScriptDetails((*this).v8_file_logger_, script);
    }

    pub unsafe fn ScriptEvent(this: *mut Self, type_: ScriptEventType, script_id: i32) {
        V8FileLogger::ScriptEvent((*this).v8_file_logger_, type_, script_id);
    }

    pub unsafe fn CodeLinePosInfoRecordEvent(
        this: *mut Self,
        code_start: usize,
        source_position_table: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        code_type: JitCodeEvent_CodeType,
    ) {
        V8FileLogger::CodeLinePosInfoRecordEvent((*this).v8_file_logger_, code_start, source_position_table, code_type);
    }

    pub unsafe fn MapCreate(this: *mut Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        V8FileLogger::MapCreate((*this).v8_file_logger_, map);
    }

    pub unsafe fn MapDetails(this: *mut Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        V8FileLogger::MapDetails((*this).v8_file_logger_, map);
    }
}

/// TODO(leszeks): Add support for logging from off-thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalLogger {
    pub v8_file_logger_: *mut V8FileLogger,
    pub is_logging_: bool,
    pub is_listening_to_code_events_: bool,
}

impl LocalLogger {
    #[inline]
    pub unsafe fn is_listening_to_code_events(self) -> bool { self.is_listening_to_code_events_ }
}
