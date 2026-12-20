// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/torque-language-server.cc

use crate::imports::strcmp;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::src::base::contextual::{
    ContextualVariableScope, ContextualVariableScopeDiagnosticsFiles, ContextualVariableScopeTorqueFileList,
};
use crate::src::torque::ls::globals::Logger;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message_handler::{handle_message, read_message, write_message};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::SourceFileMap;

pub unsafe fn wrapped_main(argc: i32, argv: *mut *const i8) -> i32 {
    rt::local!(log_scope, ContextualVariableScope<Logger, Logger>);
    ContextualVariableScope::<Logger, Logger>::construct_4(log_scope);
    let _log_scope = rt::guard(log_scope);
    rt::local!(files_scope, ContextualVariableScopeTorqueFileList);
    ContextualVariableScopeTorqueFileList::construct_3(files_scope);
    let _files_scope = rt::guard(files_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2(server_data_scope);
    let _server_data_scope = rt::guard(server_data_scope);
    rt::local!(source_file_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
        source_file_map_scope,
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
    let _source_file_map_scope = rt::guard(source_file_map_scope);
    rt::local!(diagnostics_files_scope, ContextualVariableScopeDiagnosticsFiles);
    ContextualVariableScopeDiagnosticsFiles::construct_3(diagnostics_files_scope);
    let _diagnostics_files_scope = rt::guard(diagnostics_files_scope);
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(c"-l".as_ptr(), *argv.offset(i as isize)) == 0 {
            i += 1;
            Logger::enable(&mut rt::scoped(string::with_s(*argv.offset(i as isize), rt::zeroed!(allocator<i8>))).0);
            break;
        }
        i = i.wrapping_add(1);
    }
    loop {
        rt::local!(message, JsonValue);
        read_message(message);
        let _message = rt::guard(message);
        // TODO(szuend): We should probably offload the actual message handling
        //               (even the parsing) to a background thread, so we can
        //               keep receiving messages. We might also receive
        //               $/cancelRequests or contet updates, that require restarts.
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            handle_message(
                {
                    *t.p() = JsonValue::new_move(message);
                    t.live()
                },
                {
                    function::<*const __policy_storage, *mut JsonValue>::construct_2::<
                        Option<unsafe fn(*mut JsonValue)>,
                        Option<unsafe fn(*mut JsonValue)>,
                    >(t_2.p(), Some(write_message));
                    t_2.live()
                },
            );
        }
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 { wrapped_main(argc, argv) }
