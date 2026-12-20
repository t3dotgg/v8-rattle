// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/torque-language-server.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__functional::function::__Cr_function_fn_b67cf;
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope, ContextualVariable_Logger_Logger_Scope,
    ContextualVariable_SourceFileMap_SourceFileMap_Scope, ContextualVariable_TorqueFileList_vector_string_Scope,
    ContextualVariable_e067_Scope,
};
use crate::src::torque::ls::globals::Logger;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message_handler::{HandleMessage, ReadMessage, WriteMessage};

pub unsafe fn WrappedMain(argc: i32, argv: *mut *const i8) -> i32 {
    rt::large!(log_scope, ContextualVariable_Logger_Logger_Scope);
    ContextualVariable_Logger_Logger_Scope::ctor(log_scope);
    let _log_scope = rt::guard(log_scope);
    let mut files_scope = rt::room!(ContextualVariable_TorqueFileList_vector_string_Scope);
    ContextualVariable_TorqueFileList_vector_string_Scope::ctor(&raw mut files_scope);
    let _files_scope = rt::guard(&raw mut files_scope);
    let mut server_data_scope = rt::room!(ContextualVariable_e067_Scope);
    ContextualVariable_e067_Scope::ctor(&raw mut server_data_scope);
    let _server_data_scope = rt::guard(&raw mut server_data_scope);
    let mut source_file_map_scope = rt::room!(ContextualVariable_SourceFileMap_SourceFileMap_Scope);
    ContextualVariable_SourceFileMap_SourceFileMap_Scope::ctor_i8_array_ref(
        &raw mut source_file_map_scope,
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
    let _source_file_map_scope = rt::guard(&raw mut source_file_map_scope);
    let mut diagnostics_files_scope = rt::room!(ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope);
    ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope::ctor(&raw mut diagnostics_files_scope);
    let _diagnostics_files_scope = rt::guard(&raw mut diagnostics_files_scope);
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(c"-l".as_ptr(), *argv.offset(i as isize)) == 0 {
            i = i.wrapping_add(1);
            {
                rt::temp!(t_1, string);
                Logger::Enable({
                    string::ctor_0(t_1.p(), *argv.offset(i as isize), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
            break;
        }
        i = i.wrapping_add(1);
    }
    loop {
        let mut message = rt::room!(JsonValue);
        ReadMessage(&raw mut message);
        let _message = rt::guard(&raw mut message);
        // TODO(szuend): We should probably offload the actual message handling
        //               (even the parsing) to a background thread, so we can
        //               keep receiving messages. We might also receive
        //               $/cancelRequests or contet updates, that require restarts.
        {
            rt::temp!(t_2, JsonValue);
            rt::large_temp!(t_3, __Cr_function_fn_b67cf);
            HandleMessage(
                {
                    JsonValue::ctor_JsonValue_ref(t_2.p(), &raw mut message);
                    t_2.live()
                },
                {
                    __Cr_function_fn_b67cf::ctor_fn_void(t_3.p(), Some(WriteMessage));
                    t_3.live()
                },
            );
        }
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 { WrappedMain(argc, argv) }
