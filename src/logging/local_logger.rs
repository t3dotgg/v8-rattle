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
use rt::{Place as _, Ptr, Text as _};

/// TODO(leszeks): Add support for logging from off-thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalLogger {
    pub v8_file_logger: Ptr<V8FileLogger>,
    pub is_logging: bool,
    pub is_listening_to_code_events: bool,
}

impl LocalLogger {
    #[inline]
    pub unsafe fn is_listening_to_code_events(self) -> bool { self.is_listening_to_code_events }

    /// TODO(leszeks): Add support for logging from off-thread.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().v8_file_logger = isolate.v8_file_logger();
        self.m().is_logging = self.v8_file_logger.is_logging();
        self.m().is_listening_to_code_events = self.v8_file_logger.is_listening_to_code_events();
    }

    pub unsafe fn script_details(&self, script: Tagged<Script>) { self.v8_file_logger.script_details(script); }

    pub unsafe fn script_event(&self, type_: ScriptEventType, script_id: i32) {
        self.v8_file_logger.script_event(type_, script_id);
    }

    pub unsafe fn code_line_pos_info_record_event(
        &self,
        code_start: usize,
        source_position_table: Tagged<TrustedByteArray>,
        code_type: JitCodeEventCodeType,
    ) {
        self.v8_file_logger.code_line_pos_info_record_event(code_start, source_position_table, code_type);
    }

    pub unsafe fn map_create(&self, map: Tagged<Map>) { self.v8_file_logger.map_create(map); }

    pub unsafe fn map_details(&self, map: Tagged<Map>) { self.v8_file_logger.map_details(map); }
}
