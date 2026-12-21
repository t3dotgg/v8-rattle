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
use crate::src::torque::ls::message_handler::{handle_message, read_message};
use crate::src::torque::ls::message_pipe::write_message_plain;
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::SourceFileMap;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn wrapped_main(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    rt::local!(log_scope, ContextualVariableScope<Logger, Logger>);
    log_scope.construct();
    let _log_scope = rt::guard(log_scope);
    rt::local!(files_scope, ContextualVariableScopeTorqueFileList);
    files_scope.construct_2();
    let _files_scope = rt::guard(files_scope);
    rt::local!(server_data_scope, ContextualVariableScope<LanguageServerData, LanguageServerData>);
    server_data_scope.construct();
    let _server_data_scope = rt::guard(server_data_scope);
    rt::local!(source_file_map_scope, ContextualVariableScope<SourceFileMap, SourceFileMap>);
    source_file_map_scope.construct(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
    let _source_file_map_scope = rt::guard(source_file_map_scope);
    rt::local!(diagnostics_files_scope, ContextualVariableScopeDiagnosticsFiles);
    diagnostics_files_scope.construct_2();
    let _diagnostics_files_scope = rt::guard(diagnostics_files_scope);
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(c"-l".as_ptr(), (*argv.offset(i as isize)).raw()) == 0 {
            i += 1;
            Logger::enable(Ptr::to(
                &mut rt::scoped(string::with_value(*argv.offset(i as isize), rt::zeroed!(allocator<i8>))).0,
            ));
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
                    *t.p().m() = JsonValue::new_move(message);
                    t.live()
                },
                {
                    t_2.p().construct_2::<Option<unsafe fn(*mut JsonValue)>, Option<unsafe fn(*mut JsonValue)>>(Some(
                        write_message_plain,
                    ));
                    t_2.live()
                },
            );
        }
    }
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 { wrapped_main(argc, argv) }
