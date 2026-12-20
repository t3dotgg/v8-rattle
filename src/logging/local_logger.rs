// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/local-logger.cc, src/logging/local-logger.h

use crate::include::v8_callbacks::JitCodeEventCodeType;
use crate::src::common::globals::ScriptEventType;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::map::Map;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::Tagged;
use crate::src::snapshot::deserializer::{MapCreate, MapDetails, ScriptDetails, ScriptEvent};

/// TODO(leszeks): Add support for logging from off-thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalLogger {
    pub v8_file_logger: *mut V8FileLogger,
    pub is_logging: bool,
    pub is_listening_to_code_events: bool,
}

impl LocalLogger {
    #[inline]
    pub unsafe fn is_listening_to_code_events(self) -> bool { self.is_listening_to_code_events }

    /// TODO(leszeks): Add support for logging from off-thread.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).v8_file_logger = Isolate::v8_file_logger(isolate);
        (*this).is_logging = V8FileLogger::is_logging((*this).v8_file_logger);
        (*this).is_listening_to_code_events = V8FileLogger::is_listening_to_code_events((*this).v8_file_logger);
    }

    pub unsafe fn script_details(this: *mut Self, script: Tagged<Script>) {
        V8FileLogger::script_details((*this).v8_file_logger, script);
    }
}

rt::forward!(LocalLogger as ScriptDetails: script_details(this: *mut Self, script: Tagged<Script>) = Self::script_details);

impl LocalLogger {
    pub unsafe fn script_event(this: *mut Self, type_: ScriptEventType, script_id: i32) {
        V8FileLogger::script_event((*this).v8_file_logger, type_, script_id);
    }
}

rt::forward!(LocalLogger as ScriptEvent: script_event(this: *mut Self, type_: ScriptEventType, script_id: i32) = Self::script_event);

impl LocalLogger {
    pub unsafe fn code_line_pos_info_record_event(
        this: *mut Self,
        code_start: usize,
        source_position_table: Tagged<TrustedByteArray>,
        code_type: JitCodeEventCodeType,
    ) {
        V8FileLogger::code_line_pos_info_record_event(
            (*this).v8_file_logger,
            code_start,
            source_position_table,
            code_type,
        );
    }

    pub unsafe fn map_create(this: *mut Self, map: Tagged<Map>) {
        V8FileLogger::map_create((*this).v8_file_logger, map);
    }
}

rt::forward!(LocalLogger as MapCreate: map_create(this: *mut Self, map: Tagged<Map>) = Self::map_create);

impl LocalLogger {
    pub unsafe fn map_details(this: *mut Self, map: Tagged<Map>) {
        V8FileLogger::map_details((*this).v8_file_logger, map);
    }
}

rt::forward!(LocalLogger as MapDetails: map_details(this: *mut Self, map: Tagged<Map>) = Self::map_details);
