// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message-handler.cc, src/torque/ls/message-handler.h

use crate::copies::lib::istream::{basic_istream, getline};
use crate::imports::{cin, cout};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapJsonValue, MapPublishDiagnosticsNotification, __map_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseSourceFileMap, optional, optional_2};
use crate::lib::ostream::{basic_ostream, flush, print_str, print_string};
use crate::lib::stdlib::atoi;
use crate::lib::string::{basic_string, eq_str};
use crate::lib::tree::{TreeIteratorPublishDiagnosticsNotification, __tree_node};
use crate::lib::utility::PairSourceId;
use crate::lib::vector::{
    VectorDeclarablePtrAllocator, VectorJsonValue_2, VectorSourceId, VectorStringAllocator, VectorTorqueMessage,
};
use crate::opaque::ValueTypePublishDiagnosticsNotification;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::platform::OS;
use crate::src::torque::ast::GenericCallableDeclaration;
use crate::src::torque::copies::src::base::contextual::CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES;
use crate::src::torque::copies::src::base::logging::cmp_eq_impl_json_value_enum;
use crate::src::torque::declarable::{
    Builtin, Callable, Declarable, GenericCallable, GenericDeclarableVtable, Macro, TypeAlias,
};
use crate::src::torque::ls::globals::{Logger, TorqueFileList};
use crate::src::torque::ls::json::{JsonValue, serialize_to_string};
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::ls::message::{
    BaseJsonAccessor, CLASS, Diagnostic, DiagnosticSeverity, DidChangeWatchedFilesParams,
    DidChangeWatchedFilesRegistrationOptions, DocumentSymbolParams, FUNCTION, FileListParams, FileSystemWatcher,
    InitializeParams, InitializeResult, JsonPosition, Location, Message, NestedJsonAccessor, PublishDiagnosticsParams,
    Range, Registration, RegistrationParams, RequestVtable, Response, ResponseArrayResult, STRUCT, ServerCapabilities,
    SymbolInformation, SymbolKind, TextDocumentIdentifier, TextDocumentPositionParams, TextDocumentSyncOptions,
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

impl ContextualVariable<DiagnosticsFiles, VectorSourceId> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> *mut *mut ContextualVariableScope<DiagnosticsFiles, VectorSourceId> {
        CONTEXTUAL_VARIABLE_TOP_DIAGNOSTICS_FILES.p()
    }
}

pub static CONTENT_LENGTH: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"Content-Length: "));

pub const CONTENT_LENGTH_SIZE: usize = size_of::<[i8; 17]>() - 1;

pub static PROTOCOL_LINE_ENDING: rt::Const<*const i8> = rt::Const::new(c"\r\n\r\n".as_ptr());

pub unsafe fn read_message(ret: *mut JsonValue) {
    rt::local!(line, basic_string<i8>);
    <basic_string<i8>>::construct(line);
    let _line = rt::guard(line);
    getline(cin.p(), line);
    if <basic_string<i8>>::rfind_str(line, CONTENT_LENGTH.p() as *const i8, usize::MAX) != 0 {
        // Invalid message, we just crash.
        Logger::log::<41>(rt::literal(b"[fatal] Did not find Content-Length ...\n\0"));
        OS::abort();
    }
    let content_length: i32 = {
        rt::temp!(t, basic_string<i8>);
        atoi(<basic_string<i8>>::c_str({
            <basic_string<i8>>::substr(t.p(), line, CONTENT_LENGTH_SIZE, usize::MAX);
            t.live()
        }))
    };
    getline(cin.p(), line);
    rt::local!(content, basic_string<i8>);
    <basic_string<i8>>::construct_with_n(content, content_length as usize, b' ' as i8, rt::zeroed!(allocator<i8>));
    let _content = rt::guard(content);
    basic_istream::read(cin.p(), <basic_string<i8>>::index_mut(content, 0), content_length as isize);
    Logger::log_string_ref(rt::literal(b"[incoming] \0"), content, rt::literal(b"\n\n\0"));
    {
        rt::temp!(t, JsonParserResult);
        JsonValue::construct_move(
            ret,
            &raw mut (*{
                parse_json(t.p(), content);
                t.live()
            })
            .value,
        );
    }
}

pub unsafe fn write_message(message: *mut JsonValue) {
    rt::local!(content, basic_string<i8>);
    serialize_to_string(content, message);
    let _content = rt::guard(content);
    Logger::log_string_ref(rt::literal(b"[outgoing] \0"), content, rt::literal(b"\n\n\0"));
    print_str(
        basic_ostream::shl_usize(
            print_str(cout.p(), CONTENT_LENGTH.p() as *const i8),
            <basic_string<i8>>::size(content),
        ),
        *PROTOCOL_LINE_ENDING.p(),
    );
    basic_ostream::shl(print_string(cout.p(), content), Some(flush));
}

pub unsafe fn reset_compilation_error_diagnostics(writer: *mut function<*const __policy_storage, *mut JsonValue>) {
    let range: *mut VectorSourceId = ContextualVariable::<DiagnosticsFiles, VectorSourceId>::get();
    for source in rt::each(VectorSourceId::begin(range).__i, VectorSourceId::end(range).__i) {
        rt::local!(notification, RequestVtable<PublishDiagnosticsParams>);
        RequestVtable::<PublishDiagnosticsParams>::construct(notification);
        let _notification = rt::guard(notification);
        {
            rt::temp!(t, basic_string<i8>);
            RequestVtable::<PublishDiagnosticsParams>::set_method_2(notification, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"textDocument/publishDiagnostics".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        rt::local!(error_file, basic_string<i8>);
        SourceFileMap::absolute_path(error_file, *source);
        let _error_file = rt::guard(error_file);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    RequestVtable::<PublishDiagnosticsParams>::params(&raw mut t, notification);
                    &raw mut t
                },
                error_file,
            );
        }
        // Trigger empty array creation.
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            [Use::new::<usize>(&mut PublishDiagnosticsParams::diagnostics_size({
                RequestVtable::<PublishDiagnosticsParams>::params(&raw mut t, notification);
                &raw mut t
            }))];
        }
        {
            rt::temp!(t, JsonValue);
            function::<*const __policy_storage, *mut JsonValue>::call_3(writer, {
                JsonValue::construct_move(t.p(), Message::get_json_value(notification as *mut Message));
                t.live()
            });
        }
    }
    VectorSourceId::assign_initializer_list_initializer_list(
        ContextualVariable::<DiagnosticsFiles, VectorSourceId>::get(),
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
        MapPublishDiagnosticsNotification::destroy_2(&raw mut (*this).notifications);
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
        let notification: *mut RequestVtable<PublishDiagnosticsParams> =
            Self::get_or_create_notification_for_source(this, id);
        let mut diagnostic = rt::room!(Diagnostic);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::add_diagnostics(&raw mut diagnostic, {
                RequestVtable::<PublishDiagnosticsParams>::params(&raw mut t, notification);
                &raw mut t
            });
        }
        Diagnostic::set_severity(&raw mut diagnostic, Self::serverity_for(this, (*message).kind) as i32);
        Diagnostic::set_message(&raw mut diagnostic, &raw const (*message).message);
        {
            rt::temp!(t, basic_string<i8>);
            Diagnostic::set_source(&raw mut diagnostic, {
                <basic_string<i8>>::construct_with_s(t.p(), c"Torque Compiler".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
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
    ) -> *mut RequestVtable<PublishDiagnosticsParams> {
        let iter: __map_iterator<TreeIteratorPublishDiagnosticsNotification> =
            MapPublishDiagnosticsNotification::find(&raw mut (*this).notifications, &raw const id);
        if ne::<
            SourceId,
            RequestVtable<PublishDiagnosticsParams>,
            __tree_node<ValueTypePublishDiagnosticsNotification, PairSourceId>,
        >(iter, MapPublishDiagnosticsNotification::end(&raw mut (*this).notifications))
        {
            return &raw mut (*__map_iterator::<TreeIteratorPublishDiagnosticsNotification>::arrow(&raw const iter))
                .second;
        }
        let notification: *mut RequestVtable<PublishDiagnosticsParams> =
            MapPublishDiagnosticsNotification::index_3(&raw mut (*this).notifications, &raw const id);
        {
            rt::temp!(t, basic_string<i8>);
            RequestVtable::<PublishDiagnosticsParams>::set_method_2(notification, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"textDocument/publishDiagnostics".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        let mut file = rt::room!(basic_string<i8>);
        if id.is_valid() {
            SourceFileMap::absolute_path(&raw mut file, id);
        } else {
            <basic_string<i8>>::construct_with_s(&raw mut file, c"<unknown>".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        let _file = rt::guard(&raw mut file);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    RequestVtable::<PublishDiagnosticsParams>::params(&raw mut t, notification);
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
        VectorTorqueMessage::begin_const(&raw const (*result).messages).__i,
        VectorTorqueMessage::end_const(&raw const (*result).messages).__i,
    ) {
        DiagnosticCollector::add_torque_message(collector, message);
    }
    let range: *mut MapPublishDiagnosticsNotification = DiagnosticCollector::notifications(collector);
    let mut begin: __map_iterator<TreeIteratorPublishDiagnosticsNotification> =
        MapPublishDiagnosticsNotification::begin(range);
    let end: __map_iterator<TreeIteratorPublishDiagnosticsNotification> = MapPublishDiagnosticsNotification::end(range);
    while ne::<
        SourceId,
        RequestVtable<PublishDiagnosticsParams>,
        __tree_node<ValueTypePublishDiagnosticsNotification, PairSourceId>,
    >(begin, end)
    {
        let pair: *mut PairSourceId =
            __map_iterator::<TreeIteratorPublishDiagnosticsNotification>::deref(&raw const begin);
        let notification = &raw mut (*pair).second;
        {
            rt::temp!(t, JsonValue);
            function::<*const __policy_storage, *mut JsonValue>::call_3(writer, {
                JsonValue::construct_move(t.p(), Message::get_json_value(notification as *mut Message));
                t.live()
            });
        }
        // Record all source files for which notifications are sent, so they
        // can be reset before the next compiler run.
        let source = &raw const (*pair).first;
        if (*source).is_valid() {
            VectorSourceId::push_back_4(ContextualVariable::<DiagnosticsFiles, VectorSourceId>::get(), *source);
        }
        __map_iterator::<TreeIteratorPublishDiagnosticsNotification>::inc(&raw mut begin);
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
        optional_2::<SourceFileMap, OptionalMoveBaseSourceFileMap>::deref_mut(&raw mut (*result).source_file_map),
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
    <basic_string<i8>>::assign_str_2(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = true;
    (*options).force_assert_statements = true;
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t, TorqueCompilerOptions);
        compile_torque_vector(result, ContextualVariable::<TorqueFileList, VectorStringAllocator>::get(), {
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
    request: *mut RequestVtable<InitializeParams>,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, Response<InitializeResult>);
    Response::<InitializeResult>::construct(response);
    let _response = rt::guard(response);
    Response::<InitializeResult>::set_id(response, RequestVtable::<InitializeParams>::id(request));
    {
        let mut t = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        let mut t_3 = rt::room!(TextDocumentSyncOptions);
        ServerCapabilities::text_document_sync(&raw mut t_3, {
            InitializeResult::capabilities(&raw mut t_2, {
                Response::<InitializeResult>::result(&raw mut t, response);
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
                    Response::<InitializeResult>::result(&raw mut t, response);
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
                    Response::<InitializeResult>::result(&raw mut t, response);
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
    {
        rt::temp!(t, JsonValue);
        function::<*const __policy_storage, *mut JsonValue>::call_3(writer, {
            JsonValue::construct_move(t.p(), Message::get_json_value(response as *mut Message));
            t.live()
        });
    }
}

pub unsafe fn handle_initialized_notification(writer: *mut function<*const __policy_storage, *mut JsonValue>) {
    rt::local!(request, RequestVtable<RegistrationParams>);
    RequestVtable::<RegistrationParams>::construct(request);
    let _request = rt::guard(request);
    // TODO(szuend): The language server needs a "global" request id counter.
    RequestVtable::<RegistrationParams>::set_id_2(request, 2000);
    {
        rt::temp!(t, basic_string<i8>);
        RequestVtable::<RegistrationParams>::set_method_2(request, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"client/registerCapability".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        });
    }
    let mut reg = rt::room!(Registration);
    {
        let mut t = rt::room!(RegistrationParams);
        RegistrationParams::add_registrations(&raw mut reg, {
            RequestVtable::<RegistrationParams>::params(&raw mut t, request);
            &raw mut t
        });
    }
    let mut options = rt::room!(DidChangeWatchedFilesRegistrationOptions);
    Registration::register_options(&raw mut options, &raw mut reg);
    let mut watcher = rt::room!(FileSystemWatcher);
    DidChangeWatchedFilesRegistrationOptions::add_watchers(&raw mut watcher, &raw mut options);
    {
        rt::temp!(t, basic_string<i8>);
        FileSystemWatcher::set_glob_pattern(&raw mut watcher, {
            <basic_string<i8>>::construct_with_s(t.p(), c"**/*.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        });
    }
    FileSystemWatcher::set_kind(&raw mut watcher, FileSystemWatcher::ALL as i32);
    {
        rt::temp!(t, basic_string<i8>);
        Registration::set_id(&raw mut reg, {
            <basic_string<i8>>::construct_with_s(t.p(), c"did-change-id".as_ptr(), rt::zeroed!(allocator<i8>));
            t.live()
        });
    }
    {
        rt::temp!(t, basic_string<i8>);
        Registration::set_method(&raw mut reg, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"workspace/didChangeWatchedFiles".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        });
    }
    {
        rt::temp!(t, JsonValue);
        function::<*const __policy_storage, *mut JsonValue>::call_3(writer, {
            JsonValue::construct_move(t.p(), Message::get_json_value(request as *mut Message));
            t.live()
        });
    }
}

pub unsafe fn handle_torque_file_list_notification(
    notification: *mut RequestVtable<FileListParams>,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    let _cmp: bool = {
        let mut t = rt::room!(FileListParams);
        rt::temp!(t_2, basic_string<i8>);
        cmp_eq_impl_json_value_enum(
            (*MapJsonValue::index_move_json_value(
                NestedJsonAccessor::object_mut({
                    RequestVtable::<FileListParams>::params(&raw mut t, notification);
                    &raw mut t
                } as *mut NestedJsonAccessor),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"files".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            ))
            .tag,
            JsonValue::ARRAY,
        )
    };
    rt::check!(_cmp, v8_fatal, c"notification.params().object()[\"files\"].tag == JsonValue::ARRAY");
    let files: *mut VectorStringAllocator = ContextualVariable::<TorqueFileList, VectorStringAllocator>::get();
    Logger::log::<27>(rt::literal(b"[info] Initial file list:\n\0"));
    let range: *mut VectorJsonValue_2 = {
        let mut t = rt::room!(FileListParams);
        rt::temp!(t_2, basic_string<i8>);
        JsonValue::to_array_mut(MapJsonValue::index_move_json_value(
            NestedJsonAccessor::object_mut({
                RequestVtable::<FileListParams>::params(&raw mut t, notification);
                &raw mut t
            } as *mut NestedJsonAccessor),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"files".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
        ))
    };
    for file_json in rt::each(VectorJsonValue_2::begin(range).__i, VectorJsonValue_2::end(range).__i) {
        check!(JsonValue::is_string(file_json), c"file_json.IsString()");
        // We only consider file URIs (there shouldn't be anything else).
        // Internally we store the URI instead of the path, eliminating the need
        // to encode it again.
        VectorStringAllocator::push_back_string_basic_string(files, JsonValue::to_string(file_json));
        Logger::log_string::<5, 2>(rt::literal(b"    \0"), JsonValue::to_string(file_json), rt::literal(b"\n\0"));
    }
    recompile_torque_with_diagnostics(
        &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
    );
}

pub unsafe fn handle_goto_definition_request(
    request: *mut RequestVtable<TextDocumentPositionParams>,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, Response<Location>);
    Response::<Location>::construct(response);
    let _response = rt::guard(response);
    Response::<Location>::set_id(response, RequestVtable::<TextDocumentPositionParams>::id(request));
    let id: SourceId = {
        let mut t = rt::room!(TextDocumentPositionParams);
        let mut t_2 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::get_source_id(TextDocumentIdentifier::uri({
            TextDocumentPositionParams::text_document(&raw mut t_2, {
                RequestVtable::<TextDocumentPositionParams>::params(&raw mut t, request);
                &raw mut t
            });
            &raw mut t_2
        }))
    };
    // Unknown source files cause an empty response which corresponds with
    // the definition not beeing found.
    if !id.is_valid() {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::set_null(response as *mut BaseJsonAccessor, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        {
            rt::temp!(t, JsonValue);
            function::<*const __policy_storage, *mut JsonValue>::call_3(writer, {
                JsonValue::construct_move(t.p(), Message::get_json_value(response as *mut Message));
                t.live()
            });
        }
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
                    RequestVtable::<TextDocumentPositionParams>::params(&raw mut t, request);
                    &raw mut t
                });
                &raw mut t_2
            }),
            JsonPosition::character({
                TextDocumentPositionParams::position(&raw mut t_4, {
                    RequestVtable::<TextDocumentPositionParams>::params(&raw mut t_3, request);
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
                    Response::<Location>::result(&raw mut t, response);
                    &raw mut t
                },
                definition,
            );
        }
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            BaseJsonAccessor::set_null(response as *mut BaseJsonAccessor, {
                <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
    {
        rt::temp!(t, JsonValue);
        function::<*const __policy_storage, *mut JsonValue>::call_3(writer, {
            JsonValue::construct_move(t.p(), Message::get_json_value(response as *mut Message));
            t.live()
        });
    }
}

pub unsafe fn handle_change_watched_files_notification(
    notification: *mut RequestVtable<DidChangeWatchedFilesParams>,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    // TODO(szuend): Implement updates to the TorqueFile list when create/delete
    //               notifications are received. Currently we simply re-compile.
    recompile_torque_with_diagnostics(
        &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
    );
}

pub unsafe fn handle_document_symbol_request(
    request: *mut RequestVtable<DocumentSymbolParams>,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, ResponseArrayResult);
    ResponseArrayResult::construct(response);
    let _response = rt::guard(response);
    ResponseArrayResult::set_id(response, RequestVtable::<DocumentSymbolParams>::id(request));
    let id: SourceId = {
        let mut t = rt::room!(DocumentSymbolParams);
        let mut t_2 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::get_source_id(TextDocumentIdentifier::uri({
            DocumentSymbolParams::text_document(&raw mut t_2, {
                RequestVtable::<DocumentSymbolParams>::params(&raw mut t, request);
                &raw mut t
            });
            &raw mut t_2
        }))
    };
    let range: *const VectorDeclarablePtrAllocator = LanguageServerData::symbols_for_source_id(id);
    for symbol in rt::each(
        VectorDeclarablePtrAllocator::begin_const(range).__i,
        VectorDeclarablePtrAllocator::end_const(range).__i,
    ) {
        if Declarable::is_macro(*symbol) {
            let macro_: *mut Macro = Macro::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            ResponseArrayResult::add_result(&raw mut info, response);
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
            ResponseArrayResult::add_result(&raw mut info, response);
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
            ResponseArrayResult::add_result(&raw mut info, response);
            SymbolInformation::set_name(
                &raw mut info,
                GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                    generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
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
            ResponseArrayResult::add_result(&raw mut sym, response);
            {
                rt::temp!(t, basic_string<i8>);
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
    use_!(Use::new::<usize>(&mut ResponseArrayResult::result_size(response)));
    {
        rt::temp!(t, JsonValue);
        function::<*const __policy_storage, *mut JsonValue>::call_3(writer, {
            JsonValue::construct_move(t.p(), Message::get_json_value(response as *mut Message));
            t.live()
        });
    }
}

pub unsafe fn handle_message(
    raw_message: *mut JsonValue,
    writer: *mut function<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(request, RequestVtable<bool>);
    {
        rt::temp!(t, JsonValue);
        RequestVtable::<bool>::construct_with_value(request, {
            JsonValue::construct_move(t.p(), raw_message);
            t.live()
        });
    }
    let _request = rt::guard(request);
    // We ignore responses for now. They are matched to requests
    // by id and don't have a method set.
    // TODO(szuend): Implement proper response handling for requests
    //               that originate from the server.
    if !RequestVtable::<bool>::has_method(request) {
        Logger::log_i32(
            rt::literal(b"[info] Unhandled response with id \0"),
            &mut RequestVtable::<bool>::id(request),
            rt::literal(b"\n\n\0"),
        );
        return;
    }
    rt::local!(method, basic_string<i8>);
    <basic_string<i8>>::construct_copy(method, RequestVtable::<bool>::method_bool(request));
    let _method = rt::guard(method);
    if eq_str(method, c"initialize".as_ptr()) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, RequestVtable<InitializeParams>);
            rt::temp!(t_3, function<*const __policy_storage, *mut JsonValue>);
            handle_initialize_request(
                {
                    RequestVtable::<InitializeParams>::construct_with_value(t_2.p(), {
                        JsonValue::construct_move(t.p(), Message::get_json_value(request as *mut Message));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    *t_3.p() = function::<*const __policy_storage, *mut JsonValue>::new_copy(writer);
                    t_3.live()
                },
            );
        }
    } else if eq_str(method, c"initialized".as_ptr()) {
        handle_initialized_notification(
            &mut rt::scoped(function::<*const __policy_storage, *mut JsonValue>::new_copy(writer)).0,
        );
    } else if eq_str(method, c"torque/fileList".as_ptr()) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, RequestVtable<FileListParams>);
            rt::temp!(t_3, function<*const __policy_storage, *mut JsonValue>);
            handle_torque_file_list_notification(
                {
                    RequestVtable::<FileListParams>::construct_with_value(t_2.p(), {
                        JsonValue::construct_move(t.p(), Message::get_json_value(request as *mut Message));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    *t_3.p() = function::<*const __policy_storage, *mut JsonValue>::new_copy(writer);
                    t_3.live()
                },
            );
        }
    } else if eq_str(method, c"textDocument/definition".as_ptr()) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, RequestVtable<TextDocumentPositionParams>);
            rt::temp!(t_3, function<*const __policy_storage, *mut JsonValue>);
            handle_goto_definition_request(
                {
                    RequestVtable::<TextDocumentPositionParams>::construct_with_value(t_2.p(), {
                        JsonValue::construct_move(t.p(), Message::get_json_value(request as *mut Message));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    *t_3.p() = function::<*const __policy_storage, *mut JsonValue>::new_copy(writer);
                    t_3.live()
                },
            );
        }
    } else if eq_str(method, c"workspace/didChangeWatchedFiles".as_ptr()) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, RequestVtable<DidChangeWatchedFilesParams>);
            rt::temp!(t_3, function<*const __policy_storage, *mut JsonValue>);
            handle_change_watched_files_notification(
                {
                    RequestVtable::<DidChangeWatchedFilesParams>::construct_with_value(t_2.p(), {
                        JsonValue::construct_move(t.p(), Message::get_json_value(request as *mut Message));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    *t_3.p() = function::<*const __policy_storage, *mut JsonValue>::new_copy(writer);
                    t_3.live()
                },
            );
        }
    } else if eq_str(method, c"textDocument/documentSymbol".as_ptr()) {
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, RequestVtable<DocumentSymbolParams>);
            rt::temp!(t_3, function<*const __policy_storage, *mut JsonValue>);
            handle_document_symbol_request(
                {
                    RequestVtable::<DocumentSymbolParams>::construct_with_value(t_2.p(), {
                        JsonValue::construct_move(t.p(), Message::get_json_value(request as *mut Message));
                        t.live()
                    });
                    t_2.live()
                },
                {
                    *t_3.p() = function::<*const __policy_storage, *mut JsonValue>::new_copy(writer);
                    t_3.live()
                },
            );
        }
    } else {
        Logger::log_string::<25, 19>(
            rt::literal(b"[error] Message of type \0"),
            method,
            rt::literal(b" is not handled!\n\n\0"),
        );
    }
}
