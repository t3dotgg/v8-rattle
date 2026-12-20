// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/torque-language-server.cc

use crate::imports::strcmp;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_SourceId, vector_string};
use crate::lib::string::basic_string;
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::torque::ls::globals::{Logger, TorqueFileList};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message_handler::{DiagnosticsFiles, HandleMessage, ReadMessage, WriteMessage};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::SourceFileMap;

pub unsafe fn WrappedMain(argc: i32, argv: *mut *const i8) -> i32 {
    rt::local!(log_scope, ContextualVariable_Scope<Logger, Logger>);
    ContextualVariable_Scope::<Logger, Logger>::base_ctor_39_7217f(log_scope);
    let _log_scope = rt::guard(log_scope);
    rt::local!(files_scope, ContextualVariable_Scope<TorqueFileList, vector_string>);
    ContextualVariable_Scope::<TorqueFileList, vector_string>::base_ctor_39_5b4ca(files_scope);
    let _files_scope = rt::guard(files_scope);
    rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
    ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    rt::local!(source_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
    ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
        source_file_map_scope,
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
    let _source_file_map_scope = rt::guard(source_file_map_scope);
    rt::local!(diagnostics_files_scope, ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId>);
    ContextualVariable_Scope::<DiagnosticsFiles, vector_SourceId>::base_ctor_39_a7155(diagnostics_files_scope);
    let _diagnostics_files_scope = rt::guard(diagnostics_files_scope);
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(c"-l".as_ptr(), *argv.offset(i as isize)) == 0 {
            i = i.wrapping_add(1);
            {
                rt::temp!(t_1, basic_string<i8>);
                Logger::Enable({
                    <basic_string<i8>>::ctor_0(t_1.p(), *argv.offset(i as isize), rt::zeroed!(allocator<i8>));
                    t_1.live()
                });
            }
            break;
        }
        i = i.wrapping_add(1);
    }
    loop {
        rt::local!(message, JsonValue);
        ReadMessage(message);
        let _message = rt::guard(message);
        // TODO(szuend): We should probably offload the actual message handling
        //               (even the parsing) to a background thread, so we can
        //               keep receiving messages. We might also receive
        //               $/cancelRequests or contet updates, that require restarts.
        {
            rt::temp!(t_2, JsonValue);
            rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            HandleMessage(
                {
                    JsonValue::ctor_JsonValue_ref(t_2.p(), message);
                    t_2.live()
                },
                {
                    __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_fn_void_fn_647_1b380(
                        t_3.p(),
                        Some(WriteMessage),
                    );
                    t_3.live()
                },
            );
        }
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 { WrappedMain(argc, argv) }
