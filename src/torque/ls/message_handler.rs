// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message-handler.cc, src/torque/ls/message-handler.h

use crate::copies::lib::istream::getline;
use crate::imports::{cin, cout};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapIteratorPublishDiagnosticsNotification, MapPublishDiagnosticsNotification, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_3;
use crate::lib::ostream::{flush_plain, print_str, print_string};
use crate::lib::stdlib::atoi;
use crate::lib::string::{eq_str, string};
use crate::lib::utility::pair;
use crate::lib::vector::{JsonArray, vector};
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariableDiagnosticsFiles, ContextualVariableScopeDiagnosticsFiles,
    ContextualVariableTorqueFileList,
};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::platform::OS;
use crate::src::torque::copies::src::base::contextual::CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES;
use crate::src::torque::declarable::{Builtin, Declarable, GenericCallable, Macro, TypeAlias};
use crate::src::torque::ls::globals::Logger;
use crate::src::torque::ls::json::{JsonValue, serialize_to_string};
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::ls::message::{
    BaseJsonAccessor, CLASS, Diagnostic, DiagnosticSeverity, DidChangeWatchedFilesNotification,
    DidChangeWatchedFilesRegistrationOptions, DocumentSymbolParams, DocumentSymbolRequest, DocumentSymbolResponse,
    FUNCTION, FileListParams, FileSystemWatcher, GotoDefinitionRequest, GotoDefinitionResponse, InitializeRequest,
    InitializeResponse, InitializeResult, JsonPosition, Location, Message, PublishDiagnosticsNotification,
    PublishDiagnosticsParams, Range, Registration, RegistrationParams, RegistrationRequest, Request, STRUCT,
    ServerCapabilities, SymbolInformation, SymbolKind, TextDocumentIdentifier, TextDocumentPositionParams,
    TextDocumentSyncOptions, TorqueFileListNotification,
};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque_vector};
use crate::src::torque::types::Type;
use crate::src::torque::utils::{TorqueMessage, TorqueMessageKind};
use rt::{Place as _, Ptr, Text as _};

/// A list of source Ids for which the LS provided diagnostic information
/// after the last compile. The LS is responsible for syncing diagnostic
/// information with the client. Before updated information can be sent,
/// old diagnostic messages have to be reset.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiagnosticsFiles {
    pub _empty: u8,
}

impl ContextualVariableDiagnosticsFiles {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> Ptr<Ptr<ContextualVariableScopeDiagnosticsFiles>> {
        CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES.p()
    }
}

pub static CONTENT_LENGTH: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"Content-Length: "));

pub const CONTENT_LENGTH_SIZE: usize = rt::len(CONTENT_LENGTH.p()) - 1;

pub static PROTOCOL_LINE_ENDING: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\r\n\r\n".as_ptr()));

pub unsafe fn read_message(ret: Ptr<JsonValue>) {
    rt::scoped!(string, line = string::new());
    getline(cin.p(), line.p());
    if line.rfind_str(CONTENT_LENGTH.p().cast(), usize::MAX) != 0 {
        // Invalid message, we just crash.
        Logger::log::<41>(Ptr::new(rt::literal(b"[fatal] Did not find Content-Length ...\n\0")));
        OS::abort();
    }
    let content_length: i32 = {
        rt::temp!(t, string);
        atoi(
            ({
                line.substr(t.p(), CONTENT_LENGTH_SIZE, usize::MAX);
                t.live()
            })
            .c_str()
            .raw(),
        )
    };
    getline(cin.p(), line.p());
    rt::scoped!(string, content = string::with_n(content_length as usize, b' ' as i8, rt::zeroed!(allocator<i8>)));
    cin.p().read(content.index_mut(0), content_length as isize);
    Logger::log_2::<12, 3>(Ptr::new(rt::literal(b"[incoming] \0")), content.p(), Ptr::new(rt::literal(b"\n\n\0")));
    *ret.m() = {
        rt::temp!(t, JsonParserResult);
        JsonValue::new_move(
            ({
                parse_json(t.p(), content.p());
                t.live()
            })
            .value
            .p(),
        )
    };
}

pub unsafe fn write_message(message: Ptr<JsonValue>) {
    rt::local!(content, string);
    serialize_to_string(content, message);
    let _content = rt::guard(content);
    Logger::log_2::<12, 3>(Ptr::new(rt::literal(b"[outgoing] \0")), content, Ptr::new(rt::literal(b"\n\n\0")));
    print_str(print_str(cout.p(), CONTENT_LENGTH.p().cast()).shl_usize(content.size()), *PROTOCOL_LINE_ENDING.p());
    print_string(cout.p(), content).shl(Some(flush_plain));
}

pub unsafe fn reset_compilation_error_diagnostics(writer: Ptr<function<*const __policy_storage, *mut JsonValue>>) {
    let range: Ptr<vector<SourceId, allocator<SourceId>>> = ContextualVariableDiagnosticsFiles::get();
    for source in rt::each(range.begin_mut().__i, range.end_mut().__i) {
        rt::local!(notification, PublishDiagnosticsNotification);
        notification.construct();
        let _notification = rt::guard(notification);
        notification.set_method_2(Ptr::to(
            &mut rt::scoped(string::with_value(c"textDocument/publishDiagnostics".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        rt::local!(error_file, string);
        SourceFileMap::absolute_path(error_file, *source);
        let _error_file = rt::guard(error_file);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            ({
                notification.params(t.p());
                t.p()
            })
            .set_uri(error_file);
        }
        // Trigger empty array creation.
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            [Use::new::<usize>(Ptr::to(
                &mut ({
                    notification.params(t.p());
                    t.p()
                })
                .diagnostics_size(),
            ))];
        }
        writer.call::<Ptr<JsonValue>>(Ptr::to(
            &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&*notification))).0,
        ));
    }
    ContextualVariableDiagnosticsFiles::get()
        .assign_initializer_list_initializer_list(initializer_list::<SourceId>::new());
}

/// Each notification must contain all diagnostics for a specific file,
/// because sending multiple notifications per file resets previously sent
/// diagnostics. Thus, two steps are needed:
///   1) collect all notifications in this class.
///   2) send one notification per entry (per file).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiagnosticCollector {
    pub notifications: MapPublishDiagnosticsNotification,
    pub suppress_lint_messages: bool,
}

impl DiagnosticCollector {
    #[inline]
    pub unsafe fn construct(&self) {
        self.notifications.construct();
        self.m().suppress_lint_messages = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.notifications.destroy_2(); }

    #[inline]
    pub unsafe fn add_torque_message(&self, message: Ptr<TorqueMessage>) {
        if !self.should_add_message_of_kind(message.kind) {
            return;
        }
        let id: SourceId =
            if message.position.to_bool_2() { message.position.arrow().source } else { SourceId::invalid() };
        let notification: Ptr<PublishDiagnosticsNotification> = self.get_or_create_notification_for_source(id);
        let mut diagnostic = rt::room!(Diagnostic);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            ({
                notification.params(t.p());
                t.p()
            })
            .add_diagnostics(diagnostic.p());
        }
        diagnostic.set_severity(self.serverity_for(message.kind) as i32);
        diagnostic.set_message(message.message.p());
        diagnostic.set_source(Ptr::to(
            &mut rt::scoped(string::with_value(c"Torque Compiler".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        if message.position.to_bool_2() {
            {
                let mut t = rt::room!(Range);
                self.populate_range_from_source_position(
                    {
                        diagnostic.range(t.p());
                        t.p()
                    },
                    message.position.deref_2(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn notifications(&self) -> Ptr<MapPublishDiagnosticsNotification> { self.notifications.p() }

    #[inline]
    pub unsafe fn get_or_create_notification_for_source(&self, id: SourceId) -> Ptr<PublishDiagnosticsNotification> {
        let iter: MapIteratorPublishDiagnosticsNotification = self.notifications.find_mut(id.p());
        if ne(iter, self.notifications.end_mut()) {
            return iter.arrow().second.p();
        }
        let notification: Ptr<PublishDiagnosticsNotification> = self.notifications.index_copy_4(id.p());
        notification.set_method_2(Ptr::to(
            &mut rt::scoped(string::with_value(c"textDocument/publishDiagnostics".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let mut file = rt::room!(string);
        if id.is_valid() {
            SourceFileMap::absolute_path(file.p(), id);
        } else {
            file = string::with_value(c"<unknown>".p(), rt::zeroed!(allocator<i8>));
        }
        let _file = rt::guard(file.p());
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            ({
                notification.params(t.p());
                t.p()
            })
            .set_uri(file.p());
        }
        notification
    }

    #[inline]
    pub unsafe fn should_add_message_of_kind(&self, kind: TorqueMessageKind) -> bool {
        // An error can easily cause a lot of false positive lint messages, due to
        // unused variables, macros, etc. Thus we suppress subsequent lint messages
        // when there are errors.
        match kind {
            TorqueMessageKind::Error => {
                self.m().suppress_lint_messages = true;
                true
            }
            TorqueMessageKind::Lint => {
                if self.suppress_lint_messages {
                    return false;
                }
                true
            }
        }
    }

    #[inline]
    pub unsafe fn populate_range_from_source_position(&self, range: Ptr<Range>, position: Ptr<SourcePosition>) {
        {
            let mut t = rt::room!(JsonPosition);
            ({
                range.start(t.p());
                t.p()
            })
            .set_line(position.start.line);
        }
        {
            let mut t = rt::room!(JsonPosition);
            ({
                range.start(t.p());
                t.p()
            })
            .set_character(position.start.column);
        }
        {
            let mut t = rt::room!(JsonPosition);
            ({
                range.end(t.p());
                t.p()
            })
            .set_line(position.end.line);
        }
        {
            let mut t = rt::room!(JsonPosition);
            ({
                range.end(t.p());
                t.p()
            })
            .set_character(position.end.column);
        }
    }

    #[inline]
    pub unsafe fn serverity_for(&self, kind: TorqueMessageKind) -> DiagnosticSeverity {
        match kind {
            TorqueMessageKind::Error => Diagnostic::ERROR,
            TorqueMessageKind::Lint => Diagnostic::WARNING,
        }
    }
}

impl rt::Destroy for DiagnosticCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiagnosticCollector) { DiagnosticCollector::destroy(&*this) }
}

pub unsafe fn send_compilation_diagnostics(
    result: Ptr<TorqueCompilerResult>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    rt::local!(collector, DiagnosticCollector);
    collector.construct();
    let _collector = rt::guard(collector);
    // TODO(szuend): Split up messages by SourceId and sort them by line number.
    for message in rt::each(result.messages.begin().__i, result.messages.end().__i) {
        collector.add_torque_message(message);
    }
    let range: Ptr<MapPublishDiagnosticsNotification> = collector.notifications();
    let begin: MapIteratorPublishDiagnosticsNotification = range.begin_mut();
    let end: MapIteratorPublishDiagnosticsNotification = range.end_mut();
    while ne(begin, end) {
        let pair: Ptr<pair<SourceId, PublishDiagnosticsNotification>> = begin.deref();
        let notification = pair.second.p();
        writer.call::<Ptr<JsonValue>>(Ptr::to(
            &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&*notification))).0,
        ));
        // Record all source files for which notifications are sent, so they
        // can be reset before the next compiler run.
        let source = pair.first.p();
        if source.is_valid() {
            ContextualVariableDiagnosticsFiles::get().push_back_copy_4(*source);
        }
        begin.inc();
    }
}

pub unsafe fn compilation_finished(
    result: Ptr<TorqueCompilerResult>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    ContextualVariable::<LanguageServerData, LanguageServerData>::get().assign_move(result.language_server_data.p());
    ContextualVariable::<SourceFileMap, SourceFileMap>::get().assign(result.source_file_map.deref_mut());
    send_compilation_diagnostics(result, Ptr::to(&mut rt::scoped(function::new_copy(writer)).0));
}

pub unsafe fn recompile_torque(writer: Ptr<function<*const __policy_storage, *mut JsonValue>>) {
    Logger::log::<34>(Ptr::new(rt::literal(b"[info] Start compilation run ...\n\0")));
    rt::local!(options, TorqueCompilerOptions);
    options.construct();
    let _options = rt::guard(options);
    options.output_directory.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
    options.m().collect_language_server_data = true;
    options.m().force_assert_statements = true;
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t, TorqueCompilerOptions);
        compile_torque_vector(result, ContextualVariableTorqueFileList::get(), {
            t.p().construct_copy(options);
            t.live()
        });
    }
    let _result = rt::guard(result);
    Logger::log::<37>(Ptr::new(rt::literal(b"[info] Finished compilation run ...\n\0")));
    {
        rt::temp!(t, TorqueCompilerResult);
        rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
        compilation_finished(
            {
                t.p().construct_move(result);
                t.live()
            },
            {
                *t_2.p().m() = function::new_copy(writer);
                t_2.live()
            },
        );
    }
}

pub unsafe fn recompile_torque_with_diagnostics(writer: Ptr<function<*const __policy_storage, *mut JsonValue>>) {
    reset_compilation_error_diagnostics(Ptr::to(&mut rt::scoped(function::new_copy(writer)).0));
    recompile_torque(Ptr::to(&mut rt::scoped(function::new_copy(writer)).0));
}

pub unsafe fn handle_initialize_request(
    request: Ptr<InitializeRequest>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    rt::local!(response, InitializeResponse);
    response.construct();
    let _response = rt::guard(response);
    response.set_id(request.id());
    {
        let mut t = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        let mut t_3 = rt::room!(TextDocumentSyncOptions);
        ({
            ({
                response.result(t.p());
                t.p()
            })
            .capabilities(t_2.p());
            t_2.p()
        })
        .text_document_sync(t_3.p());
    }
    {
        let mut t = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        ({
            ({
                response.result(t.p());
                t.p()
            })
            .capabilities(t_2.p());
            t_2.p()
        })
        .set_definition_provider(true);
    }
    {
        let mut t = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        ({
            ({
                response.result(t.p());
                t.p()
            })
            .capabilities(t_2.p());
            t_2.p()
        })
        .set_document_symbol_provider(true);
    }
    // TODO(szuend): Register for document synchronisation here,
    //               so we work with the content that the client
    //               provides, not directly read from files.
    // TODO(szuend): Check that the client actually supports dynamic
    //               "workspace/didChangeWatchedFiles" capability.
    // TODO(szuend): Check if client supports "LocationLink". This will
    //               influence the result of "goto definition".
    writer.call::<Ptr<JsonValue>>(Ptr::to(&mut rt::scoped(JsonValue::new_move(Message::get_json_value(&*response))).0));
}

pub unsafe fn handle_initialized_notification(writer: Ptr<function<*const __policy_storage, *mut JsonValue>>) {
    rt::local!(request, RegistrationRequest);
    request.construct();
    let _request = rt::guard(request);
    // TODO(szuend): The language server needs a "global" request id counter.
    request.set_id_2(2000);
    request.set_method_2(Ptr::to(
        &mut rt::scoped(string::with_value(c"client/registerCapability".p(), rt::zeroed!(allocator<i8>))).0,
    ));
    let mut reg = rt::room!(Registration);
    {
        let mut t = rt::room!(RegistrationParams);
        ({
            request.params(t.p());
            t.p()
        })
        .add_registrations(reg.p());
    }
    let mut options = rt::room!(DidChangeWatchedFilesRegistrationOptions);
    reg.register_options(options.p());
    let mut watcher = rt::room!(FileSystemWatcher);
    options.add_watchers(watcher.p());
    watcher
        .set_glob_pattern(Ptr::to(&mut rt::scoped(string::with_value(c"**/*.tq".p(), rt::zeroed!(allocator<i8>))).0));
    watcher.set_kind(FileSystemWatcher::ALL as i32);
    reg.set_id(Ptr::to(&mut rt::scoped(string::with_value(c"did-change-id".p(), rt::zeroed!(allocator<i8>))).0));
    reg.set_method(Ptr::to(
        &mut rt::scoped(string::with_value(c"workspace/didChangeWatchedFiles".p(), rt::zeroed!(allocator<i8>))).0,
    ));
    writer.call::<Ptr<JsonValue>>(Ptr::to(&mut rt::scoped(JsonValue::new_move(Message::get_json_value(&*request))).0));
}

pub unsafe fn handle_torque_file_list_notification(
    notification: Ptr<TorqueFileListNotification>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    let _cmp: bool = {
        let mut t = rt::room!(FileListParams);
        ({
            notification.params(t.p());
            t.p()
        })
        .object_mut()
        .index_json_value(Ptr::to(&mut rt::scoped(string::with_value(c"files".p(), rt::zeroed!(allocator<i8>))).0))
        .tag == JsonValue::ARRAY
    };
    rt::check!(_cmp, v8_fatal, c"notification.params().object()[\"files\"].tag == JsonValue::ARRAY");
    let files: Ptr<vector<string, allocator<string>>> = ContextualVariableTorqueFileList::get();
    Logger::log::<27>(Ptr::new(rt::literal(b"[info] Initial file list:\n\0")));
    let range: Ptr<JsonArray> = {
        let mut t = rt::room!(FileListParams);
        ({
            notification.params(t.p());
            t.p()
        })
        .object_mut()
        .index_json_value(Ptr::to(&mut rt::scoped(string::with_value(c"files".p(), rt::zeroed!(allocator<i8>))).0))
        .to_array_mut()
    };
    for file_json in rt::each(range.begin_mut().__i, range.end_mut().__i) {
        check!(file_json.is_string(), c"file_json.IsString()");
        // We only consider file URIs (there shouldn't be anything else).
        // Internally we store the URI instead of the path, eliminating the need
        // to encode it again.
        files.push_back_copy_5(file_json.to_string());
        Logger::log_2::<5, 2>(Ptr::new(rt::literal(b"    \0")), file_json.to_string(), Ptr::new(rt::literal(b"\n\0")));
    }
    recompile_torque_with_diagnostics(Ptr::to(&mut rt::scoped(function::new_copy(writer)).0));
}

pub unsafe fn handle_goto_definition_request(
    request: Ptr<GotoDefinitionRequest>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    rt::local!(response, GotoDefinitionResponse);
    response.construct();
    let _response = rt::guard(response);
    response.set_id(request.id());
    let id: SourceId = {
        let mut t = rt::room!(TextDocumentPositionParams);
        let mut t_2 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::get_source_id(
            ({
                ({
                    request.params(t.p());
                    t.p()
                })
                .text_document(t_2.p());
                t_2.p()
            })
            .uri(),
        )
    };
    // Unknown source files cause an empty response which corresponds with
    // the definition not beeing found.
    if !id.is_valid() {
        BaseJsonAccessor::set_null(
            &*response,
            Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.call::<Ptr<JsonValue>>(Ptr::to(
            &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&*response))).0,
        ));
        return;
    }
    let pos: LineAndColumn = {
        let mut t = rt::room!(TextDocumentPositionParams);
        let mut t_2 = rt::room!(JsonPosition);
        let mut t_3 = rt::room!(TextDocumentPositionParams);
        let mut t_4 = rt::room!(JsonPosition);
        LineAndColumn::with_unknown_offset(
            ({
                ({
                    request.params(t.p());
                    t.p()
                })
                .position(t_2.p());
                t_2.p()
            })
            .line(),
            ({
                ({
                    request.params(t_3.p());
                    t_3.p()
                })
                .position(t_4.p());
                t_4.p()
            })
            .character(),
        )
    };
    let maybe_definition: optional_3<SourcePosition> = LanguageServerData::find_definition(id, pos);
    if maybe_definition.to_bool_2() {
        let definition = *maybe_definition.deref_mut();
        {
            let mut t = rt::room!(Location);
            ({
                response.result(t.p());
                t.p()
            })
            .set_to(definition);
        }
    } else {
        BaseJsonAccessor::set_null(
            &*response,
            Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }
    writer.call::<Ptr<JsonValue>>(Ptr::to(&mut rt::scoped(JsonValue::new_move(Message::get_json_value(&*response))).0));
}

pub unsafe fn handle_change_watched_files_notification(
    notification: Ptr<DidChangeWatchedFilesNotification>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    // TODO(szuend): Implement updates to the TorqueFile list when create/delete
    //               notifications are received. Currently we simply re-compile.
    recompile_torque_with_diagnostics(Ptr::to(&mut rt::scoped(function::new_copy(writer)).0));
}

pub unsafe fn handle_document_symbol_request(
    request: Ptr<DocumentSymbolRequest>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    rt::local!(response, DocumentSymbolResponse);
    response.construct();
    let _response = rt::guard(response);
    response.set_id(request.id());
    let id: SourceId = {
        let mut t = rt::room!(DocumentSymbolParams);
        let mut t_2 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::get_source_id(
            ({
                ({
                    request.params(t.p());
                    t.p()
                })
                .text_document(t_2.p());
                t_2.p()
            })
            .uri(),
        )
    };
    let range: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>> = LanguageServerData::symbols_for_source_id(id);
    for symbol in rt::each(range.begin().__i, range.end().__i) {
        rt::dcheck!((*symbol).is_user_defined());
        if (*symbol).is_macro() {
            let macro_: Ptr<Macro> = Macro::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            response.add_result(info.p());
            info.set_name(macro_.readable_name());
            info.set_kind(FUNCTION as i32);
            {
                let mut t = rt::room!(Location);
                ({
                    info.location(t.p());
                    t.p()
                })
                .set_to(macro_.position());
            }
        } else if (*symbol).is_builtin() {
            let builtin: Ptr<Builtin> = Builtin::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            response.add_result(info.p());
            info.set_name(builtin.readable_name());
            info.set_kind(FUNCTION as i32);
            {
                let mut t = rt::room!(Location);
                ({
                    info.location(t.p());
                    t.p()
                })
                .set_to(builtin.position());
            }
        } else if (*symbol).is_generic_callable() {
            let generic: Ptr<GenericCallable> = GenericCallable::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            response.add_result(info.p());
            info.set_name(generic.name());
            info.set_kind(FUNCTION as i32);
            {
                let mut t = rt::room!(Location);
                ({
                    info.location(t.p());
                    t.p()
                })
                .set_to(generic.position());
            }
        } else if (*symbol).is_type_alias() {
            let type_: Ptr<Type> = TypeAlias::cast(*symbol).type_();
            let kind: SymbolKind = if type_.is_class_type() { CLASS } else { STRUCT };
            let mut sym = rt::room!(SymbolInformation);
            response.add_result(sym.p());
            {
                rt::temp!(t, string);
                sym.set_name({
                    type_.to_string(t.p());
                    t.live()
                });
            }
            sym.set_kind(kind as i32);
            {
                let mut t = rt::room!(Location);
                ({
                    sym.location(t.p());
                    t.p()
                })
                .set_to((*symbol).position());
            }
        }
    }
    // Trigger empty array creation in case no symbols were found.
    use_2!(Use::new::<usize>(Ptr::to(&mut response.result_size())));
    writer.call::<Ptr<JsonValue>>(Ptr::to(&mut rt::scoped(JsonValue::new_move(response.get_json_value())).0));
}

pub unsafe fn handle_message(
    raw_message: Ptr<JsonValue>,
    writer: Ptr<function<*const __policy_storage, *mut JsonValue>>,
) {
    rt::scoped!(
        Request<bool>,
        request = Request::<bool>::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_message)).0))
    );
    // We ignore responses for now. They are matched to requests
    // by id and don't have a method set.
    // TODO(szuend): Implement proper response handling for requests
    //               that originate from the server.
    if !request.has_method() {
        Logger::log_i32(
            Ptr::new(rt::literal(b"[info] Unhandled response with id \0")),
            Ptr::to(&mut request.id()),
            Ptr::new(rt::literal(b"\n\n\0")),
        );
        return;
    }
    rt::scoped!(string, method = string::new_copy(request.method_bool()));
    if eq_str(method.p(), c"initialize".p()) {
        handle_initialize_request(
            Ptr::to(
                &mut rt::scoped(InitializeRequest::new(Ptr::to(
                    &mut rt::scoped(JsonValue::new_move(request.get_json_value())).0,
                )))
                .0,
            ),
            Ptr::to(&mut rt::scoped(function::new_copy(writer)).0),
        );
    } else if eq_str(method.p(), c"initialized".p()) {
        handle_initialized_notification(Ptr::to(&mut rt::scoped(function::new_copy(writer)).0));
    } else if eq_str(method.p(), c"torque/fileList".p()) {
        handle_torque_file_list_notification(
            Ptr::to(
                &mut rt::scoped(TorqueFileListNotification::new(Ptr::to(
                    &mut rt::scoped(JsonValue::new_move(request.get_json_value())).0,
                )))
                .0,
            ),
            Ptr::to(&mut rt::scoped(function::new_copy(writer)).0),
        );
    } else if eq_str(method.p(), c"textDocument/definition".p()) {
        handle_goto_definition_request(
            Ptr::to(
                &mut rt::scoped(GotoDefinitionRequest::new(Ptr::to(
                    &mut rt::scoped(JsonValue::new_move(request.get_json_value())).0,
                )))
                .0,
            ),
            Ptr::to(&mut rt::scoped(function::new_copy(writer)).0),
        );
    } else if eq_str(method.p(), c"workspace/didChangeWatchedFiles".p()) {
        handle_change_watched_files_notification(
            Ptr::to(
                &mut rt::scoped(DidChangeWatchedFilesNotification::new(Ptr::to(
                    &mut rt::scoped(JsonValue::new_move(request.get_json_value())).0,
                )))
                .0,
            ),
            Ptr::to(&mut rt::scoped(function::new_copy(writer)).0),
        );
    } else if eq_str(method.p(), c"textDocument/documentSymbol".p()) {
        handle_document_symbol_request(
            Ptr::to(
                &mut rt::scoped(DocumentSymbolRequest::new(Ptr::to(
                    &mut rt::scoped(JsonValue::new_move(request.get_json_value())).0,
                )))
                .0,
            ),
            Ptr::to(&mut rt::scoped(function::new_copy(writer)).0),
        );
    } else {
        Logger::log_2::<25, 19>(
            Ptr::new(rt::literal(b"[error] Message of type \0")),
            method.p(),
            Ptr::new(rt::literal(b" is not handled!\n\n\0")),
        );
    }
}
