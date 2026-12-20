// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message-handler.cc, src/torque/ls/message-handler.h

use crate::copies::lib::istream::{getline, istream};
use crate::imports::{cin, cout};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{JsonObject, MapIteratorPublishDiagnosticsNotification, MapPublishDiagnosticsNotification, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalSourceFileMap, optional};
use crate::lib::ostream::{flush, ostream, print_str, print_string};
use crate::lib::stdlib::atoi;
use crate::lib::string::{eq_str, string};
use crate::lib::tree::TreeNodePublishDiagnosticsNotification;
use crate::lib::utility::pair;
use crate::lib::vector::{JsonArray, vector};
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariableDiagnosticsFiles, ContextualVariableScopeDiagnosticsFiles,
    ContextualVariableTorqueFileList,
};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::platform::OS;
use crate::src::torque::ast::GenericCallableDeclaration;
use crate::src::torque::copies::src::base::contextual::CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES;
use crate::src::torque::copies::src::base::logging::cmp_eq_impl_json_value_enum;
use crate::src::torque::declarable::{Builtin, Callable, Declarable, GenericCallable, GenericDeclarable, Macro, TypeAlias};
use crate::src::torque::ls::globals::Logger;
use crate::src::torque::ls::json::{JsonValue, serialize_to_string};
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::ls::message::{
    BaseJsonAccessor, CLASS, Diagnostic, DiagnosticSeverity, DidChangeWatchedFilesNotification,
    DidChangeWatchedFilesRegistrationOptions, DocumentSymbolParams, DocumentSymbolRequest, DocumentSymbolResponse,
    FUNCTION, FileListParams, FileSystemWatcher, GotoDefinitionRequest, GotoDefinitionResponse, InitializeRequest,
    InitializeResponse, InitializeResult, JsonPosition, Location, Message, NestedJsonAccessor,
    PublishDiagnosticsNotification, PublishDiagnosticsParams, Range, Registration, RegistrationParams,
    RegistrationRequest, Request, STRUCT, ServerCapabilities, SymbolInformation, SymbolKind, TextDocumentIdentifier,
    TextDocumentPositionParams, TextDocumentSyncOptions, TorqueFileListNotification,
};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::{TorqueCompilerOptions, TorqueCompilerResult, compile_torque_vector};
use crate::src::torque::types::{Type, TypeBase};
use crate::src::torque::utils::{TorqueMessage, TorqueMessageKind};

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
    pub unsafe fn exported_top() -> *mut *mut ContextualVariableScopeDiagnosticsFiles {
        CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES.p()
    }
}

pub static CONTENT_LENGTH: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"Content-Length: "));

pub const CONTENT_LENGTH_SIZE: usize = rt::len(CONTENT_LENGTH.p()) - 1;

pub static PROTOCOL_LINE_ENDING: rt::Const<*const i8> = rt::Const::new(c"\r\n\r\n".as_ptr());

pub unsafe fn read_message(ret: *mut JsonValue) {
    rt::scoped!(string, line = string::new());
    getline(cin.p(), &raw mut line);
    if string::rfind_str(&raw const line, CONTENT_LENGTH.p() as *const i8, usize::MAX) != 0 {
        // Invalid message, we just crash.
        Logger::log::<41>(rt::literal(b"[fatal] Did not find Content-Length ...\n\0"));
        OS::abort();
    }
    let content_length: i32 = {
        rt::temp!(t, string);
        atoi(string::c_str({
            string::substr(t.p(), &raw const line, CONTENT_LENGTH_SIZE, usize::MAX);
            t.live()
        }))
    };
    getline(cin.p(), &raw mut line);
    rt::scoped!(string, content = string::with_n(content_length as usize, b' ' as i8, rt::zeroed!(allocator<i8>)));
    istream::read(cin.p(), string::index_mut(&raw mut content, 0), content_length as isize);
    Logger::log_string_ref(rt::literal(b"[incoming] \0"), &raw mut content, rt::literal(b"\n\n\0"));
    *ret = {
        rt::temp!(t, JsonParserResult);
        JsonValue::new_move(
            &raw mut (*{
                parse_json(t.p(), &raw const content);
                t.live()
            })
            .value,
        )
    };
}

pub unsafe fn write_message(message: *mut JsonValue) {
    rt::local!(content, string);
    serialize_to_string(content, message);
    let _content = rt::guard(content);
    Logger::log_string_ref(rt::literal(b"[outgoing] \0"), content, rt::literal(b"\n\n\0"));
    print_str(
        ostream::shl_usize(print_str(cout.p(), CONTENT_LENGTH.p() as *const i8), string::size(content)),
        *PROTOCOL_LINE_ENDING.p(),
    );
    ostream::shl(print_string(cout.p(), content), Some(flush));
}

pub unsafe fn reset_compilation_error_diagnostics(writer: *mut function<*const __policy_storage, *mut JsonValue>) {
    let range: *mut vector<SourceId, allocator<SourceId>> = ContextualVariableDiagnosticsFiles::get();
    for source in rt::each(
        vector::<SourceId, allocator<SourceId>>::begin_mut(range).__i,
        vector::<SourceId, allocator<SourceId>>::end_mut(range).__i,
    ) {
        rt::local!(notification, PublishDiagnosticsNotification);
        PublishDiagnosticsNotification::construct(notification);
        let _notification = rt::guard(notification);
        PublishDiagnosticsNotification::set_method_2(
            notification,
            &rt::scoped(string::with_s(c"textDocument/publishDiagnostics".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        rt::local!(error_file, string);
        SourceFileMap::absolute_path(error_file, *source);
        let _error_file = rt::guard(error_file);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    PublishDiagnosticsNotification::params(&raw mut t, notification);
                    &raw mut t
                },
                error_file,
            );
        }
        // Trigger empty array creation.
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            [Use::new::<usize>(&mut PublishDiagnosticsParams::diagnostics_size({
                PublishDiagnosticsNotification::params(&raw mut t, notification);
                &raw mut t
            }))];
        }
        function::<*const __policy_storage, *mut JsonValue>::call_2(
            writer,
            &mut rt::scoped(JsonValue::new_move(Message::get_json_value(notification as *mut Message))).0,
        );
    }
    vector::<SourceId, allocator<SourceId>>::assign_initializer_list_initializer_list(
        ContextualVariableDiagnosticsFiles::get(),
        initializer_list::<SourceId>::new(),
    );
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
    pub unsafe fn construct(this: *mut Self) {
        MapPublishDiagnosticsNotification::construct(&raw mut (*this).notifications);
        (*this).suppress_lint_messages = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapPublishDiagnosticsNotification::destroy_7(&raw mut (*this).notifications);
    }

    #[inline]
    pub unsafe fn add_torque_message(this: *mut Self, message: *const TorqueMessage) {
        if !Self::should_add_message_of_kind(this, (*message).kind) {
            return;
        }
        let id: SourceId = if optional::<SourcePosition>::to_bool_2(&raw const (*message).position) {
            (*optional::<SourcePosition>::arrow(&raw const (*message).position)).source
        } else {
            SourceId::invalid()
        };
        let notification: *mut PublishDiagnosticsNotification = Self::get_or_create_notification_for_source(this, id);
        let mut diagnostic = rt::room!(Diagnostic);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::add_diagnostics(&raw mut diagnostic, {
                PublishDiagnosticsNotification::params(&raw mut t, notification);
                &raw mut t
            });
        }
        Diagnostic::set_severity(&raw mut diagnostic, Self::serverity_for(this, (*message).kind) as i32);
        Diagnostic::set_message(&raw mut diagnostic, &raw const (*message).message);
        Diagnostic::set_source(
            &raw mut diagnostic,
            &rt::scoped(string::with_s(c"Torque Compiler".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        if optional::<SourcePosition>::to_bool_2(&raw const (*message).position) {
            {
                let mut t = rt::room!(Range);
                Self::populate_range_from_source_position(
                    this,
                    {
                        Diagnostic::range(&raw mut t, &raw mut diagnostic);
                        &raw mut t
                    },
                    optional::<SourcePosition>::deref_2(&raw const (*message).position),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn notifications(this: *mut Self) -> *mut MapPublishDiagnosticsNotification {
        &raw mut (*this).notifications
    }

    #[inline]
    pub unsafe fn get_or_create_notification_for_source(
        this: *mut Self,
        id: SourceId,
    ) -> *mut PublishDiagnosticsNotification {
        let iter: MapIteratorPublishDiagnosticsNotification =
            MapPublishDiagnosticsNotification::find_mut_7(&raw mut (*this).notifications, &raw const id);
        if ne::<SourceId, PublishDiagnosticsNotification, TreeNodePublishDiagnosticsNotification>(
            iter,
            MapPublishDiagnosticsNotification::end_mut(&raw mut (*this).notifications),
        ) {
            return &raw mut (*MapIteratorPublishDiagnosticsNotification::arrow(&raw const iter)).second;
        }
        let notification: *mut PublishDiagnosticsNotification =
            MapPublishDiagnosticsNotification::index_copy_source_id(&raw mut (*this).notifications, &raw const id);
        PublishDiagnosticsNotification::set_method_2(
            notification,
            &rt::scoped(string::with_s(c"textDocument/publishDiagnostics".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        let mut file = rt::room!(string);
        if id.is_valid() {
            SourceFileMap::absolute_path(&raw mut file, id);
        } else {
            file = string::with_s(c"<unknown>".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        let _file = rt::guard(&raw mut file);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    PublishDiagnosticsNotification::params(&raw mut t, notification);
                    &raw mut t
                },
                &raw const file,
            );
        }
        notification
    }

    #[inline]
    pub unsafe fn should_add_message_of_kind(this: *mut Self, kind: TorqueMessageKind) -> bool {
        // An error can easily cause a lot of false positive lint messages, due to
        // unused variables, macros, etc. Thus we suppress subsequent lint messages
        // when there are errors.
        match kind {
            TorqueMessageKind::Error => {
                (*this).suppress_lint_messages = true;
                true
            }
            TorqueMessageKind::Lint => {
                if (*this).suppress_lint_messages {
                    return false;
                }
                true
            }
        }
    }

    #[inline]
    pub unsafe fn populate_range_from_source_position(
        this: *mut Self,
        range: *mut Range,
        position: *const SourcePosition,
    ) {
        {
            let mut t = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::start(&raw mut t, range);
                    &raw mut t
                },
                (*position).start.line,
            );
        }
        {
            let mut t = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::start(&raw mut t, range);
                    &raw mut t
                },
                (*position).start.column,
            );
        }
        {
            let mut t = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::end(&raw mut t, range);
                    &raw mut t
                },
                (*position).end.line,
            );
        }
        {
            let mut t = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::end(&raw mut t, range);
                    &raw mut t
                },
                (*position).end.column,
            );
        }
    }

    #[inline]
    pub unsafe fn serverity_for(this: *mut Self, kind: TorqueMessageKind) -> DiagnosticSeverity {
        match kind {
            TorqueMessageKind::Error => Diagnostic::ERROR,
            TorqueMessageKind::Lint => Diagnostic::WARNING,
        }
    }
}

impl rt::Destroy for DiagnosticCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiagnosticCollector) { DiagnosticCollector::destroy(this) }
}

pub unsafe fn send_compilation_diagnostics(
    result: *const TorqueCompilerResult,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(collector, DiagnosticCollector);
    DiagnosticCollector::construct(collector);
    let _collector = rt::guard(collector);
    // TODO(szuend): Split up messages by SourceId and sort them by line number.
    for message in rt::each(
        vector::<TorqueMessage, allocator<TorqueMessage>>::begin(&raw const (*result).messages).__i,
        vector::<TorqueMessage, allocator<TorqueMessage>>::end(&raw const (*result).messages).__i,
    ) {
        DiagnosticCollector::add_torque_message(collector, message);
    }
    let range: *mut MapPublishDiagnosticsNotification = DiagnosticCollector::notifications(collector);
    let mut begin: MapIteratorPublishDiagnosticsNotification = MapPublishDiagnosticsNotification::begin_mut(range);
    let end: MapIteratorPublishDiagnosticsNotification = MapPublishDiagnosticsNotification::end_mut(range);
    while ne::<SourceId, PublishDiagnosticsNotification, TreeNodePublishDiagnosticsNotification>(begin, end) {
        let pair: *mut pair<SourceId, PublishDiagnosticsNotification> =
            MapIteratorPublishDiagnosticsNotification::deref(&raw const begin);
        let notification = &raw mut (*pair).second;
        function::<*const __policy_storage, *mut JsonValue>::call_2(
            writer,
            &mut rt::scoped(JsonValue::new_move(Message::get_json_value(notification as *mut Message))).0,
        );
        // Record all source files for which notifications are sent, so they
        // can be reset before the next compiler run.
        let source = &raw const (*pair).first;
        if (*source).is_valid() {
            vector::<SourceId, allocator<SourceId>>::push_back_copy_5(
                ContextualVariableDiagnosticsFiles::get(),
                *source,
            );
        }
        MapIteratorPublishDiagnosticsNotification::inc(&raw mut begin);
    }
}

pub unsafe fn compilation_finished(
    result: *mut TorqueCompilerResult,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    LanguageServerData::assign_move(
        ContextualVariable::<LanguageServerData, LanguageServerData>::get(),
        &raw mut (*result).language_server_data,
    );
    SourceFileMap::assign(
        ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
        OptionalSourceFileMap::deref_mut(&raw mut (*result).source_file_map),
    );
    send_compilation_diagnostics(
        result,
        &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
    );
}

pub unsafe fn recompile_torque(writer: *mut function<*const __policy_storage, *mut JsonValue>) {
    Logger::log::<34>(rt::literal(b"[info] Start compilation run ...\n\0"));
    rt::local!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::construct(options);
    let _options = rt::guard(options);
    string::assign_str_2(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = true;
    (*options).force_assert_statements = true;
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t, TorqueCompilerOptions);
        compile_torque_vector(result, ContextualVariableTorqueFileList::get(), {
            TorqueCompilerOptions::construct_copy(t.p(), options);
            t.live()
        });
    }
    let _result = rt::guard(result);
    Logger::log::<37>(rt::literal(b"[info] Finished compilation run ...\n\0"));
    {
        rt::temp!(t, TorqueCompilerResult);
        rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
        compilation_finished(
            {
                TorqueCompilerResult::construct_move(t.p(), result);
                t.live()
            },
            {
                *t_2.p() = function::<*const __policy_storage, *mut JsonValue>::new_copy(writer);
                t_2.live()
            },
        );
    }
}

pub unsafe fn recompile_torque_with_diagnostics(writer: *mut function<*const __policy_storage, *mut JsonValue>) {
    reset_compilation_error_diagnostics(
        &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
    );
    recompile_torque(&mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0);
}

pub unsafe fn handle_initialize_request(
    request: *mut InitializeRequest,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, InitializeResponse);
    InitializeResponse::construct(response);
    let _response = rt::guard(response);
    InitializeResponse::set_id(response, InitializeRequest::id(request));
    {
        let mut t = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        let mut t_3 = rt::room!(TextDocumentSyncOptions);
        ServerCapabilities::text_document_sync(&raw mut t_3, {
            InitializeResult::capabilities(&raw mut t_2, {
                InitializeResponse::result(&raw mut t, response);
                &raw mut t
            });
            &raw mut t_2
        });
    }
    {
        let mut t = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        ServerCapabilities::set_definition_provider(
            {
                InitializeResult::capabilities(&raw mut t_2, {
                    InitializeResponse::result(&raw mut t, response);
                    &raw mut t
                });
                &raw mut t_2
            },
            true,
        );
    }
    {
        let mut t = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        ServerCapabilities::set_document_symbol_provider(
            {
                InitializeResult::capabilities(&raw mut t_2, {
                    InitializeResponse::result(&raw mut t, response);
                    &raw mut t
                });
                &raw mut t_2
            },
            true,
        );
    }
    // TODO(szuend): Register for document synchronisation here,
    //               so we work with the content that the client
    //               provides, not directly read from files.
    // TODO(szuend): Check that the client actually supports dynamic
    //               "workspace/didChangeWatchedFiles" capability.
    // TODO(szuend): Check if client supports "LocationLink". This will
    //               influence the result of "goto definition".
    function::<*const __policy_storage, *mut JsonValue>::call_2(
        writer,
        &mut rt::scoped(JsonValue::new_move(Message::get_json_value(response as *mut Message))).0,
    );
}

pub unsafe fn handle_initialized_notification(writer: *mut function<*const __policy_storage, *mut JsonValue>) {
    rt::local!(request, RegistrationRequest);
    RegistrationRequest::construct(request);
    let _request = rt::guard(request);
    // TODO(szuend): The language server needs a "global" request id counter.
    RegistrationRequest::set_id_2(request, 2000);
    RegistrationRequest::set_method_2(
        request,
        &rt::scoped(string::with_s(c"client/registerCapability".as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    let mut reg = rt::room!(Registration);
    {
        let mut t = rt::room!(RegistrationParams);
        RegistrationParams::add_registrations(&raw mut reg, {
            RegistrationRequest::params(&raw mut t, request);
            &raw mut t
        });
    }
    let mut options = rt::room!(DidChangeWatchedFilesRegistrationOptions);
    Registration::register_options(&raw mut options, &raw mut reg);
    let mut watcher = rt::room!(FileSystemWatcher);
    DidChangeWatchedFilesRegistrationOptions::add_watchers(&raw mut watcher, &raw mut options);
    FileSystemWatcher::set_glob_pattern(
        &raw mut watcher,
        &rt::scoped(string::with_s(c"**/*.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    FileSystemWatcher::set_kind(&raw mut watcher, FileSystemWatcher::ALL as i32);
    Registration::set_id(
        &raw mut reg,
        &rt::scoped(string::with_s(c"did-change-id".as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    Registration::set_method(
        &raw mut reg,
        &rt::scoped(string::with_s(c"workspace/didChangeWatchedFiles".as_ptr(), rt::zeroed!(allocator<i8>))).0,
    );
    function::<*const __policy_storage, *mut JsonValue>::call_2(
        writer,
        &mut rt::scoped(JsonValue::new_move(Message::get_json_value(request as *mut Message))).0,
    );
}

pub unsafe fn handle_torque_file_list_notification(
    notification: *mut TorqueFileListNotification,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    let _cmp: bool = {
        let mut t = rt::room!(FileListParams);
        cmp_eq_impl_json_value_enum(
            (*JsonObject::index_json_value(
                NestedJsonAccessor::object_mut({
                    TorqueFileListNotification::params(&raw mut t, notification);
                    &raw mut t
                } as *mut NestedJsonAccessor),
                &mut rt::scoped(string::with_s(c"files".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            ))
            .tag,
            JsonValue::ARRAY,
        )
    };
    rt::check!(_cmp, v8_fatal, c"notification.params().object()[\"files\"].tag == JsonValue::ARRAY");
    let files: *mut vector<string, allocator<string>> = ContextualVariableTorqueFileList::get();
    Logger::log::<27>(rt::literal(b"[info] Initial file list:\n\0"));
    let range: *mut JsonArray = {
        let mut t = rt::room!(FileListParams);
        JsonValue::to_array_mut(JsonObject::index_json_value(
            NestedJsonAccessor::object_mut({
                TorqueFileListNotification::params(&raw mut t, notification);
                &raw mut t
            } as *mut NestedJsonAccessor),
            &mut rt::scoped(string::with_s(c"files".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ))
    };
    for file_json in rt::each(JsonArray::begin_mut(range).__i, JsonArray::end_mut(range).__i) {
        check!(JsonValue::is_string(file_json), c"file_json.IsString()");
        // We only consider file URIs (there shouldn't be anything else).
        // Internally we store the URI instead of the path, eliminating the need
        // to encode it again.
        vector::<string, allocator<string>>::push_back_copy_string_basic_string(files, JsonValue::to_string(file_json));
        Logger::log_string::<5, 2>(rt::literal(b"    \0"), JsonValue::to_string(file_json), rt::literal(b"\n\0"));
    }
    recompile_torque_with_diagnostics(
        &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
    );
}

pub unsafe fn handle_goto_definition_request(
    request: *mut GotoDefinitionRequest,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, GotoDefinitionResponse);
    GotoDefinitionResponse::construct(response);
    let _response = rt::guard(response);
    GotoDefinitionResponse::set_id(response, GotoDefinitionRequest::id(request));
    let id: SourceId = {
        let mut t = rt::room!(TextDocumentPositionParams);
        let mut t_2 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::get_source_id(TextDocumentIdentifier::uri({
            TextDocumentPositionParams::text_document(&raw mut t_2, {
                GotoDefinitionRequest::params(&raw mut t, request);
                &raw mut t
            });
            &raw mut t_2
        }))
    };
    // Unknown source files cause an empty response which corresponds with
    // the definition not beeing found.
    if !id.is_valid() {
        BaseJsonAccessor::set_null(
            response as *mut BaseJsonAccessor,
            &rt::scoped(string::with_s(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        function::<*const __policy_storage, *mut JsonValue>::call_2(
            writer,
            &mut rt::scoped(JsonValue::new_move(Message::get_json_value(response as *mut Message))).0,
        );
        return;
    }
    let pos: LineAndColumn = {
        let mut t = rt::room!(TextDocumentPositionParams);
        let mut t_2 = rt::room!(JsonPosition);
        let mut t_3 = rt::room!(TextDocumentPositionParams);
        let mut t_4 = rt::room!(JsonPosition);
        LineAndColumn::with_unknown_offset(
            JsonPosition::line({
                TextDocumentPositionParams::position(&raw mut t_2, {
                    GotoDefinitionRequest::params(&raw mut t, request);
                    &raw mut t
                });
                &raw mut t_2
            }),
            JsonPosition::character({
                TextDocumentPositionParams::position(&raw mut t_4, {
                    GotoDefinitionRequest::params(&raw mut t_3, request);
                    &raw mut t_3
                });
                &raw mut t_4
            }),
        )
    };
    let mut maybe_definition: optional<SourcePosition> = LanguageServerData::find_definition(id, pos);
    if optional::<SourcePosition>::to_bool_2(&raw const maybe_definition) {
        let definition = *optional::<SourcePosition>::deref_mut_2(&raw mut maybe_definition);
        {
            let mut t = rt::room!(Location);
            Location::set_to(
                {
                    GotoDefinitionResponse::result(&raw mut t, response);
                    &raw mut t
                },
                definition,
            );
        }
    } else {
        BaseJsonAccessor::set_null(
            response as *mut BaseJsonAccessor,
            &rt::scoped(string::with_s(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    function::<*const __policy_storage, *mut JsonValue>::call_2(
        writer,
        &mut rt::scoped(JsonValue::new_move(Message::get_json_value(response as *mut Message))).0,
    );
}

pub unsafe fn handle_change_watched_files_notification(
    notification: *mut DidChangeWatchedFilesNotification,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    // TODO(szuend): Implement updates to the TorqueFile list when create/delete
    //               notifications are received. Currently we simply re-compile.
    recompile_torque_with_diagnostics(
        &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
    );
}

pub unsafe fn handle_document_symbol_request(
    request: *mut DocumentSymbolRequest,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, DocumentSymbolResponse);
    DocumentSymbolResponse::construct(response);
    let _response = rt::guard(response);
    DocumentSymbolResponse::set_id(response, DocumentSymbolRequest::id(request));
    let id: SourceId = {
        let mut t = rt::room!(DocumentSymbolParams);
        let mut t_2 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::get_source_id(TextDocumentIdentifier::uri({
            DocumentSymbolParams::text_document(&raw mut t_2, {
                DocumentSymbolRequest::params(&raw mut t, request);
                &raw mut t
            });
            &raw mut t_2
        }))
    };
    let range: *const vector<*mut Declarable, allocator<*mut Declarable>> =
        LanguageServerData::symbols_for_source_id(id);
    for symbol in rt::each(
        vector::<*mut Declarable, allocator<*mut Declarable>>::begin(range).__i,
        vector::<*mut Declarable, allocator<*mut Declarable>>::end(range).__i,
    ) {
        if Declarable::is_macro(*symbol) {
            let macro_: *mut Macro = Macro::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, response);
            SymbolInformation::set_name(&raw mut info, Callable::readable_name(macro_ as *const Callable));
            SymbolInformation::set_kind(&raw mut info, FUNCTION as i32);
            {
                let mut t = rt::room!(Location);
                Location::set_to(
                    {
                        SymbolInformation::location(&raw mut t, &raw mut info);
                        &raw mut t
                    },
                    Declarable::position(macro_ as *const Declarable),
                );
            }
        } else if Declarable::is_builtin(*symbol) {
            let builtin: *mut Builtin = Builtin::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, response);
            SymbolInformation::set_name(&raw mut info, Callable::readable_name(builtin as *const Callable));
            SymbolInformation::set_kind(&raw mut info, FUNCTION as i32);
            {
                let mut t = rt::room!(Location);
                Location::set_to(
                    {
                        SymbolInformation::location(&raw mut t, &raw mut info);
                        &raw mut t
                    },
                    Declarable::position(builtin as *const Declarable),
                );
            }
        } else if Declarable::is_generic_callable(*symbol) {
            let generic: *mut GenericCallable = GenericCallable::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, response);
            SymbolInformation::set_name(
                &raw mut info,
                GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                    generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
                ),
            );
            SymbolInformation::set_kind(&raw mut info, FUNCTION as i32);
            {
                let mut t = rt::room!(Location);
                Location::set_to(
                    {
                        SymbolInformation::location(&raw mut t, &raw mut info);
                        &raw mut t
                    },
                    Declarable::position(generic as *const Declarable),
                );
            }
        } else if Declarable::is_type_alias(*symbol) {
            let type_: *const Type = TypeAlias::type_(TypeAlias::cast(*symbol));
            let kind: SymbolKind = if TypeBase::is_class_type(type_ as *const TypeBase) { CLASS } else { STRUCT };
            let mut sym = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut sym, response);
            {
                rt::temp!(t, string);
                SymbolInformation::set_name(&raw mut sym, {
                    Type::to_string(t.p(), type_);
                    t.live()
                });
            }
            SymbolInformation::set_kind(&raw mut sym, kind as i32);
            {
                let mut t = rt::room!(Location);
                Location::set_to(
                    {
                        SymbolInformation::location(&raw mut t, &raw mut sym);
                        &raw mut t
                    },
                    Declarable::position(*symbol),
                );
            }
        }
    }
    // Trigger empty array creation in case no symbols were found.
    use_!(Use::new::<usize>(&mut DocumentSymbolResponse::result_size(response)));
    function::<*const __policy_storage, *mut JsonValue>::call_2(
        writer,
        &mut rt::scoped(JsonValue::new_move(Message::get_json_value(response as *mut Message))).0,
    );
}

pub unsafe fn handle_message(
    raw_message: *mut JsonValue,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::scoped!(Request<bool>, request = Request::<bool>::new(&mut rt::scoped(JsonValue::new_move(raw_message)).0));
    // We ignore responses for now. They are matched to requests
    // by id and don't have a method set.
    // TODO(szuend): Implement proper response handling for requests
    //               that originate from the server.
    if !Request::<bool>::has_method(&raw const request) {
        Logger::log_i32(
            rt::literal(b"[info] Unhandled response with id \0"),
            &mut Request::<bool>::id(&raw const request),
            rt::literal(b"\n\n\0"),
        );
        return;
    }
    rt::scoped!(string, method = string::new_copy(Request::<bool>::method_bool(&raw const request)));
    if eq_str(&raw const method, c"initialize".as_ptr()) {
        handle_initialize_request(
            &mut rt::scoped(InitializeRequest::new(
                &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&raw mut request.base))).0,
            ))
            .0,
            &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
        );
    } else if eq_str(&raw const method, c"initialized".as_ptr()) {
        handle_initialized_notification(
            &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
        );
    } else if eq_str(&raw const method, c"torque/fileList".as_ptr()) {
        handle_torque_file_list_notification(
            &mut rt::scoped(TorqueFileListNotification::new(
                &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&raw mut request.base))).0,
            ))
            .0,
            &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
        );
    } else if eq_str(&raw const method, c"textDocument/definition".as_ptr()) {
        handle_goto_definition_request(
            &mut rt::scoped(GotoDefinitionRequest::new(
                &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&raw mut request.base))).0,
            ))
            .0,
            &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
        );
    } else if eq_str(&raw const method, c"workspace/didChangeWatchedFiles".as_ptr()) {
        handle_change_watched_files_notification(
            &mut rt::scoped(DidChangeWatchedFilesNotification::new(
                &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&raw mut request.base))).0,
            ))
            .0,
            &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
        );
    } else if eq_str(&raw const method, c"textDocument/documentSymbol".as_ptr()) {
        handle_document_symbol_request(
            &mut rt::scoped(DocumentSymbolRequest::new(
                &mut rt::scoped(JsonValue::new_move(Message::get_json_value(&raw mut request.base))).0,
            ))
            .0,
            &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
        );
    } else {
        Logger::log_string::<25, 19>(
            rt::literal(b"[error] Message of type \0"),
            &raw const method,
            rt::literal(b" is not handled!\n\n\0"),
        );
    }
}
