// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message-handler.cc

use crate::imports::{cin, cout};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::stdlib::atoi;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::platform::platform::OS;
use crate::src::torque::copies::lib::__functional::function::__Cr_function_fn_b67cf;
use crate::src::torque::copies::lib::__optional::optional::{optional_SourceFileMap, optional_SourcePosition};
use crate::src::torque::copies::lib::__utility::pair::pair_const_SourceId_4ea1;
use crate::src::torque::copies::lib::__vector::vector::{
    JsonArray, vector_Declarable_ptr, vector_SourceId, vector_TorqueMessage,
};
use crate::src::torque::copies::lib::initializer_list::initializer_list_SourceId;
use crate::src::torque::copies::lib::map::{
    JsonObject, __map_iterator_ca5e, map_SourceId_5811, op_ne___map_iterator_ca5e_ref,
};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_DiagnosticsFiles_vector_SourceId, ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope,
    ContextualVariable_DiagnosticsFiles_vector_SourceId_top_, ContextualVariable_SourceFileMap_SourceFileMap,
    ContextualVariable_TorqueFileList_vector_string, ContextualVariable_e067,
};
use crate::src::torque::copies::src::base::logging::CmpEQImpl_Enum_Enum;
use crate::src::torque::declarable::{
    Builtin, Callable, Declarable, GenericCallable, GenericDeclarable_Callable_ptr_6e9c, Macro, TypeAlias,
};
use crate::src::torque::ls::globals::Logger;
use crate::src::torque::ls::json::{JsonValue, SerializeToString};
use crate::src::torque::ls::json_parser::{JsonParserResult, ParseJson};
use crate::src::torque::ls::message::{
    BaseJsonAccessor, Diagnostic, Diagnostic_DiagnosticSeverity, DidChangeWatchedFilesNotification,
    DidChangeWatchedFilesRegistrationOptions, DocumentSymbolParams, DocumentSymbolRequest, DocumentSymbolResponse,
    FileListParams, FileSystemWatcher, GotoDefinitionRequest, GotoDefinitionResponse, InitializeRequest,
    InitializeResponse, InitializeResult, JsonPosition, Location, Message, NestedJsonAccessor,
    PublishDiagnosticsNotification, PublishDiagnosticsParams, Range, Registration, RegistrationParams,
    RegistrationRequest, Request_bool, ServerCapabilities, SymbolInformation, SymbolKind, TextDocumentIdentifier,
    TextDocumentPositionParams, TextDocumentSyncOptions, TorqueFileListNotification, kClass, kFunction, kStruct,
};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::{CompileTorque_vector_string_ref, TorqueCompilerOptions, TorqueCompilerResult};
use crate::src::torque::types::{Type, TypeBase};
use crate::src::torque::utils::{TorqueMessage, TorqueMessage_Kind, torque_message_kind};

impl ContextualVariable_DiagnosticsFiles_vector_SourceId {
    pub unsafe fn ExportedTop() -> *mut *mut ContextualVariable_DiagnosticsFiles_vector_SourceId_Scope {
        ContextualVariable_DiagnosticsFiles_vector_SourceId_top_.p()
    }
}

pub static kContentLength: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"Content-Length: "));

pub const kContentLengthSize: usize = size_of::<[i8; 17]>() - 1;

pub static kProtocolLineEnding: rt::Const<*const i8> = rt::Const::new(c"\r\n\r\n".as_ptr());

pub unsafe fn ReadMessage(ret: *mut JsonValue) {
    let mut line = rt::room!(string);
    string::ctor(&raw mut line);
    let _line = rt::guard(&raw mut line);
    getline_i8_char_traits_i8_allocator_i8(cin.p(), &raw mut line);
    if string::rfind_i8_ptr_usize_const(&raw const line, kContentLength.p() as *const i8, usize::MAX) != 0 {
        // Invalid message, we just crash.
        Logger::torque_Log_i8_array_ref_i8_array_ref_33_2aaf0(
            c"[fatal] Did not find Content-Length ...\n".as_ptr() as *const [i8; 41]
        );
        OS::Abort();
    }
    let content_length: i32 = {
        rt::temp!(t_1, string);
        atoi(string::c_str({
            string::substr(t_1.p(), &raw const line, kContentLengthSize, usize::MAX);
            t_1.live()
        }))
    };
    getline_i8_char_traits_i8_allocator_i8(cin.p(), &raw mut line);
    let mut content = rt::room!(string);
    string::ctor_0_usize(&raw mut content, content_length as usize, b' ' as i8, rt::zeroed!(allocator_i8));
    let _content = rt::guard(&raw mut content);
    istream::read(cin.p(), string::op_index(&raw mut content, 0), content_length as isize);
    Logger::Log_i8_array_ref_938c(
        c"[incoming] ".as_ptr() as *const [i8; 12],
        &raw mut content,
        c"\n\n".as_ptr() as *const [i8; 3],
    );
    {
        rt::large_temp!(t_2, JsonParserResult);
        JsonValue::ctor_JsonValue_ref(
            ret,
            &raw mut (*{
                ParseJson(t_2.p(), &raw const content);
                t_2.live()
            })
            .value,
        );
    }
}

pub unsafe fn WriteMessage(message: *mut JsonValue) {
    let mut content = rt::room!(string);
    SerializeToString(&raw mut content, message);
    let _content = rt::guard(&raw mut content);
    Logger::Log_i8_array_ref_938c(
        c"[outgoing] ".as_ptr() as *const [i8; 12],
        &raw mut content,
        c"\n\n".as_ptr() as *const [i8; 3],
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(cout.p(), kContentLength.p() as *const i8),
            string::size(&raw const content),
        ),
        *kProtocolLineEnding.p(),
    );
    ostream::__Cr_op_shl_fn_54236(
        op_shl_i8_char_traits_i8_allocator_i8(cout.p(), &raw const content),
        Some(flush_i8_char_traits_i8),
    );
}

pub unsafe fn ResetCompilationErrorDiagnostics(writer: *mut __Cr_function_fn_b67cf) {
    let range_1: *mut vector_SourceId = ContextualVariable_DiagnosticsFiles_vector_SourceId::Get();
    for source in rt::each(vector_SourceId::begin(range_1).__i_, vector_SourceId::end(range_1).__i_) {
        let mut notification = rt::room!(PublishDiagnosticsNotification);
        PublishDiagnosticsNotification::ctor(&raw mut notification);
        let _notification = rt::guard(&raw mut notification);
        {
            rt::temp!(t_1, string);
            PublishDiagnosticsNotification::set_method(&raw mut notification, {
                string::ctor_0(t_1.p(), c"textDocument/publishDiagnostics".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        let mut error_file = rt::room!(string);
        SourceFileMap::AbsolutePath(&raw mut error_file, *source);
        let _error_file = rt::guard(&raw mut error_file);
        {
            let mut t_2 = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    PublishDiagnosticsNotification::params(&raw mut t_2, &raw mut notification);
                    &raw mut t_2
                },
                &raw const error_file,
            );
        }
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = {
                let mut t_3 = rt::room!(PublishDiagnosticsParams);
                [Use::new_usize(&mut PublishDiagnosticsParams::diagnostics_size({
                    PublishDiagnosticsNotification::params(&raw mut t_3, &raw mut notification);
                    &raw mut t_3
                }))]
            };
        }
        {
            rt::temp!(t_4, JsonValue);
            __Cr_function_fn_b67cf::call(writer, {
                JsonValue::ctor_JsonValue_ref(t_4.p(), Message::GetJsonValue(&raw mut notification.base));
                t_4.live()
            });
        }
    }
    vector_SourceId::op_assign(
        ContextualVariable_DiagnosticsFiles_vector_SourceId::Get(),
        initializer_list_SourceId::new(),
    );
}

// Each notification must contain all diagnostics for a specific file,
// because sending multiple notifications per file resets previously sent
// diagnostics. Thus, two steps are needed:
//   1) collect all notifications in this class.
//   2) send one notification per entry (per file).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiagnosticCollector {
    pub notifications_: map_SourceId_5811,
    pub suppress_lint_messages_: bool,
}

impl rt::Destroy for DiagnosticCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiagnosticCollector) { DiagnosticCollector::dtor(this) }
}

impl DiagnosticCollector {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_SourceId_5811::ctor(&raw mut (*this).notifications_);
        (*this).suppress_lint_messages_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_SourceId_5811::dtor(&raw mut (*this).notifications_); }

    #[inline]
    pub unsafe fn AddTorqueMessage(this: *mut Self, message: *const TorqueMessage) {
        if !Self::ShouldAddMessageOfKind(this, (*message).kind) {
            return;
        }
        let id: SourceId = if optional_SourcePosition::__Cr_to_bool_const_85fa2(&raw const (*message).position) {
            (*optional_SourcePosition::__Cr_op_arrow_const_15df7(&raw const (*message).position)).source
        } else {
            SourceId::Invalid()
        };
        let notification: *mut PublishDiagnosticsNotification = Self::GetOrCreateNotificationForSource(this, id);
        let mut diagnostic = rt::room!(Diagnostic);
        {
            let mut t_1 = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::add_diagnostics(&raw mut diagnostic, {
                PublishDiagnosticsNotification::params(&raw mut t_1, notification);
                &raw mut t_1
            });
        }
        Diagnostic::set_severity(&raw mut diagnostic, Self::ServerityFor(this, (*message).kind) as i32);
        Diagnostic::set_message(&raw mut diagnostic, &raw const (*message).message);
        {
            rt::temp!(t_2, string);
            Diagnostic::set_source(&raw mut diagnostic, {
                string::ctor_0(t_2.p(), c"Torque Compiler".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            });
        }
        if optional_SourcePosition::__Cr_to_bool_const_85fa2(&raw const (*message).position) {
            {
                let mut t_3 = rt::room!(Range);
                Self::PopulateRangeFromSourcePosition(
                    this,
                    {
                        Diagnostic::range(&raw mut t_3, &raw mut diagnostic);
                        &raw mut t_3
                    },
                    optional_SourcePosition::op_deref_const(&raw const (*message).position),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn notifications(this: *mut Self) -> *mut map_SourceId_5811 { &raw mut (*this).notifications_ }

    #[inline]
    pub unsafe fn GetOrCreateNotificationForSource(
        this: *mut Self,
        id: SourceId,
    ) -> *mut PublishDiagnosticsNotification {
        let iter = map_SourceId_5811::find(&raw mut (*this).notifications_, &raw const id);
        if op_ne___map_iterator_ca5e_ref(iter, map_SourceId_5811::end(&raw mut (*this).notifications_)) {
            return &raw mut (*__map_iterator_ca5e::op_arrow(&raw const iter)).second;
        }
        let notification: *mut PublishDiagnosticsNotification =
            map_SourceId_5811::op_index(&raw mut (*this).notifications_, &raw const id);
        {
            rt::temp!(t_1, string);
            PublishDiagnosticsNotification::set_method(notification, {
                string::ctor_0(t_1.p(), c"textDocument/publishDiagnostics".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        let mut file = rt::room!(string);
        if id.IsValid() {
            SourceFileMap::AbsolutePath(&raw mut file, id);
        } else {
            string::ctor_0(&raw mut file, c"<unknown>".as_ptr(), rt::zeroed!(allocator_i8));
        }
        let _file = rt::guard(&raw mut file);
        {
            let mut t_2 = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    PublishDiagnosticsNotification::params(&raw mut t_2, notification);
                    &raw mut t_2
                },
                &raw const file,
            );
        }
        notification
    }

    #[inline]
    pub unsafe fn ShouldAddMessageOfKind(this: *mut Self, kind: TorqueMessage_Kind) -> bool {
        // An error can easily cause a lot of false positive lint messages, due to
        // unused variables, macros, etc. Thus we suppress subsequent lint messages
        // when there are errors.
        match kind {
            torque_message_kind::kError => {
                (*this).suppress_lint_messages_ = true;
                return true;
            }
            torque_message_kind::kLint => {
                if (*this).suppress_lint_messages_ {
                    return false;
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn PopulateRangeFromSourcePosition(this: *mut Self, range: *mut Range, position: *const SourcePosition) {
        {
            let mut t_1 = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::start(&raw mut t_1, range);
                    &raw mut t_1
                },
                (*position).start.line,
            );
        }
        {
            let mut t_2 = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::start(&raw mut t_2, range);
                    &raw mut t_2
                },
                (*position).start.column,
            );
        }
        {
            let mut t_3 = rt::room!(JsonPosition);
            JsonPosition::set_line(
                {
                    Range::end(&raw mut t_3, range);
                    &raw mut t_3
                },
                (*position).end.line,
            );
        }
        {
            let mut t_4 = rt::room!(JsonPosition);
            JsonPosition::set_character(
                {
                    Range::end(&raw mut t_4, range);
                    &raw mut t_4
                },
                (*position).end.column,
            );
        }
    }

    #[inline]
    pub unsafe fn ServerityFor(this: *mut Self, kind: TorqueMessage_Kind) -> Diagnostic_DiagnosticSeverity {
        match kind {
            torque_message_kind::kError => return Diagnostic::kError,
            torque_message_kind::kLint => return Diagnostic::kWarning,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn SendCompilationDiagnostics(result: *const TorqueCompilerResult, writer: *mut __Cr_function_fn_b67cf) {
    let mut collector = rt::room!(DiagnosticCollector);
    DiagnosticCollector::ctor(&raw mut collector);
    let _collector = rt::guard(&raw mut collector);
    // TODO(szuend): Split up messages by SourceId and sort them by line number.
    for message in rt::each(
        vector_TorqueMessage::begin_const(&raw const (*result).messages).__i_,
        vector_TorqueMessage::end_const(&raw const (*result).messages).__i_,
    ) {
        DiagnosticCollector::AddTorqueMessage(&raw mut collector, message);
    }
    let range_2: *mut map_SourceId_5811 = DiagnosticCollector::notifications(&raw mut collector);
    let mut begin_2 = map_SourceId_5811::begin(range_2);
    let end_2 = map_SourceId_5811::end(range_2);
    while op_ne___map_iterator_ca5e_ref(begin_2, end_2) {
        let pair: *mut pair_const_SourceId_4ea1 = __map_iterator_ca5e::op_deref(&raw const begin_2);
        let notification: *mut PublishDiagnosticsNotification = &raw mut (*pair).second;
        {
            rt::temp!(t_1, JsonValue);
            __Cr_function_fn_b67cf::call(writer, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), Message::GetJsonValue(notification as *mut Message));
                t_1.live()
            });
        }
        // Record all source files for which notifications are sent, so they
        // can be reset before the next compiler run.
        let source: *const SourceId = &raw const (*pair).first;
        if (*source).IsValid() {
            vector_SourceId::__Cr_push_back_SourceId_ref_51f73(
                ContextualVariable_DiagnosticsFiles_vector_SourceId::Get(),
                source,
            );
        }
        __map_iterator_ca5e::op_inc(&raw mut begin_2);
    }
}

pub unsafe fn CompilationFinished(result: *mut TorqueCompilerResult, writer: *mut __Cr_function_fn_b67cf) {
    LanguageServerData::op_assign(ContextualVariable_e067::Get(), &raw mut (*result).language_server_data);
    SourceFileMap::op_assign(
        ContextualVariable_SourceFileMap_SourceFileMap::Get(),
        optional_SourceFileMap::__Cr_op_deref_e99a0(&raw mut (*result).source_file_map),
    );
    SendCompilationDiagnostics(result, &mut rt::scoped(__Cr_function_fn_b67cf::new(writer)).0);
}

pub unsafe fn RecompileTorque(writer: *mut __Cr_function_fn_b67cf) {
    Logger::torque_Log_i8_array_ref_i8_array_ref_33_e2df7(
        c"[info] Start compilation run ...\n".as_ptr() as *const [i8; 34]
    );
    rt::large!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::ctor(options);
    let _options = rt::guard(options);
    string::op_assign_i8_ptr(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = true;
    (*options).force_assert_statements = true;
    rt::large!(result, TorqueCompilerResult);
    {
        rt::large_temp!(t_1, TorqueCompilerOptions);
        CompileTorque_vector_string_ref(result, ContextualVariable_TorqueFileList_vector_string::Get(), {
            TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_1.p(), options);
            t_1.live()
        });
    }
    let _result = rt::guard(result);
    Logger::torque_Log_i8_array_ref_i8_array_ref_33_62685(
        c"[info] Finished compilation run ...\n".as_ptr() as *const [i8; 37]
    );
    {
        rt::large_temp!(t_2, TorqueCompilerResult);
        rt::temp!(t_3, __Cr_function_fn_b67cf);
        CompilationFinished(
            {
                TorqueCompilerResult::ctor_TorqueCompilerResult_ref(t_2.p(), result);
                t_2.live()
            },
            {
                *t_3.p() = __Cr_function_fn_b67cf::new(writer);
                t_3.live()
            },
        );
    }
}

pub unsafe fn RecompileTorqueWithDiagnostics(writer: *mut __Cr_function_fn_b67cf) {
    ResetCompilationErrorDiagnostics(&mut rt::scoped(__Cr_function_fn_b67cf::new(writer)).0);
    RecompileTorque(&mut rt::scoped(__Cr_function_fn_b67cf::new(writer)).0);
}

pub unsafe fn HandleInitializeRequest(request: *mut InitializeRequest, writer: *mut __Cr_function_fn_b67cf) {
    let mut response = rt::room!(InitializeResponse);
    InitializeResponse::ctor(&raw mut response);
    let _response = rt::guard(&raw mut response);
    InitializeResponse::set_id(&raw mut response, InitializeRequest::id(request));
    {
        let mut t_3 = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        let mut t_1 = rt::room!(TextDocumentSyncOptions);
        ServerCapabilities::textDocumentSync(&raw mut t_1, {
            InitializeResult::capabilities(&raw mut t_2, {
                InitializeResponse::result(&raw mut t_3, &raw mut response);
                &raw mut t_3
            });
            &raw mut t_2
        });
        &raw mut t_1
    };
    {
        let mut t_5 = rt::room!(InitializeResult);
        let mut t_4 = rt::room!(ServerCapabilities);
        ServerCapabilities::set_definitionProvider(
            {
                InitializeResult::capabilities(&raw mut t_4, {
                    InitializeResponse::result(&raw mut t_5, &raw mut response);
                    &raw mut t_5
                });
                &raw mut t_4
            },
            true,
        );
    }
    {
        let mut t_7 = rt::room!(InitializeResult);
        let mut t_6 = rt::room!(ServerCapabilities);
        ServerCapabilities::set_documentSymbolProvider(
            {
                InitializeResult::capabilities(&raw mut t_6, {
                    InitializeResponse::result(&raw mut t_7, &raw mut response);
                    &raw mut t_7
                });
                &raw mut t_6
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
        rt::temp!(t_8, JsonValue);
        __Cr_function_fn_b67cf::call(writer, {
            JsonValue::ctor_JsonValue_ref(t_8.p(), Message::GetJsonValue(&raw mut response.base));
            t_8.live()
        });
    }
}

pub unsafe fn HandleInitializedNotification(writer: *mut __Cr_function_fn_b67cf) {
    let mut request = rt::room!(RegistrationRequest);
    RegistrationRequest::ctor(&raw mut request);
    let _request = rt::guard(&raw mut request);
    // TODO(szuend): The language server needs a "global" request id counter.
    RegistrationRequest::set_id(&raw mut request, 2000);
    {
        rt::temp!(t_1, string);
        RegistrationRequest::set_method(&raw mut request, {
            string::ctor_0(t_1.p(), c"client/registerCapability".as_ptr(), rt::zeroed!(allocator_i8));
            t_1.live()
        });
    }
    let mut reg = rt::room!(Registration);
    {
        let mut t_2 = rt::room!(RegistrationParams);
        RegistrationParams::add_registrations(&raw mut reg, {
            RegistrationRequest::params(&raw mut t_2, &raw mut request);
            &raw mut t_2
        });
    }
    let mut options = rt::room!(DidChangeWatchedFilesRegistrationOptions);
    Registration::registerOptions_a6bc(&raw mut options, &raw mut reg);
    let mut watcher = rt::room!(FileSystemWatcher);
    DidChangeWatchedFilesRegistrationOptions::add_watchers(&raw mut watcher, &raw mut options);
    {
        rt::temp!(t_3, string);
        FileSystemWatcher::set_globPattern(&raw mut watcher, {
            string::ctor_0(t_3.p(), c"**/*.tq".as_ptr(), rt::zeroed!(allocator_i8));
            t_3.live()
        });
    }
    FileSystemWatcher::set_kind(&raw mut watcher, FileSystemWatcher::kAll as i32);
    {
        rt::temp!(t_4, string);
        Registration::set_id(&raw mut reg, {
            string::ctor_0(t_4.p(), c"did-change-id".as_ptr(), rt::zeroed!(allocator_i8));
            t_4.live()
        });
    }
    {
        rt::temp!(t_5, string);
        Registration::set_method(&raw mut reg, {
            string::ctor_0(t_5.p(), c"workspace/didChangeWatchedFiles".as_ptr(), rt::zeroed!(allocator_i8));
            t_5.live()
        });
    }
    {
        rt::temp!(t_6, JsonValue);
        __Cr_function_fn_b67cf::call(writer, {
            JsonValue::ctor_JsonValue_ref(t_6.p(), Message::GetJsonValue(&raw mut request.base));
            t_6.live()
        });
    }
}

pub unsafe fn HandleTorqueFileListNotification(
    notification: *mut TorqueFileListNotification,
    writer: *mut __Cr_function_fn_b67cf,
) {
    let _cmp: bool = {
        let mut t_1 = rt::room!(FileListParams);
        rt::temp!(t_2, string);
        CmpEQImpl_Enum_Enum(
            (*JsonObject::__Cr_op_index_string_ref_b3dc1(
                NestedJsonAccessor::object({
                    TorqueFileListNotification::params(&raw mut t_1, notification);
                    &raw mut t_1
                } as *mut NestedJsonAccessor),
                {
                    string::ctor_0(t_2.p(), c"files".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
            ))
            .tag,
            JsonValue::ARRAY,
        )
    };
    rt::check!(_cmp, V8_Fatal, c"notification.params().object()[\"files\"].tag == JsonValue::ARRAY");
    let files: *mut vector_string = ContextualVariable_TorqueFileList_vector_string::Get();
    Logger::torque_Log_i8_array_ref_i8_array_ref_33_48a93(c"[info] Initial file list:\n".as_ptr() as *const [i8; 27]);
    let range_1: *mut JsonArray = {
        let mut t_3 = rt::room!(FileListParams);
        rt::temp!(t_4, string);
        JsonValue::ToArray(JsonObject::__Cr_op_index_string_ref_b3dc1(
            NestedJsonAccessor::object({
                TorqueFileListNotification::params(&raw mut t_3, notification);
                &raw mut t_3
            } as *mut NestedJsonAccessor),
            {
                string::ctor_0(t_4.p(), c"files".as_ptr(), rt::zeroed!(allocator_i8));
                t_4.live()
            },
        ))
    };
    for file_json in rt::each(JsonArray::begin(range_1).__i_, JsonArray::end(range_1).__i_) {
        rt::check!(JsonValue::IsString(file_json), V8_Fatal, c"file_json.IsString()");
        // We only consider file URIs (there shouldn't be anything else).
        // Internally we store the URI instead of the path, eliminating the need
        // to encode it again.
        vector_string::__Cr_push_back_string_ref_4b0a3(files, JsonValue::ToString(file_json));
        Logger::Log_i8_array_ref_c888(
            c"    ".as_ptr() as *const [i8; 5],
            JsonValue::ToString(file_json),
            c"\n".as_ptr() as *const [i8; 2],
        );
    }
    RecompileTorqueWithDiagnostics(&mut rt::scoped(__Cr_function_fn_b67cf::new(writer)).0);
}

pub unsafe fn HandleGotoDefinitionRequest(request: *mut GotoDefinitionRequest, writer: *mut __Cr_function_fn_b67cf) {
    let mut response = rt::room!(GotoDefinitionResponse);
    GotoDefinitionResponse::ctor(&raw mut response);
    let _response = rt::guard(&raw mut response);
    GotoDefinitionResponse::set_id(&raw mut response, GotoDefinitionRequest::id(request));
    let id: SourceId = {
        let mut t_2 = rt::room!(TextDocumentPositionParams);
        let mut t_1 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::GetSourceId(TextDocumentIdentifier::uri({
            TextDocumentPositionParams::textDocument(&raw mut t_1, {
                GotoDefinitionRequest::params(&raw mut t_2, request);
                &raw mut t_2
            });
            &raw mut t_1
        }))
    };
    // Unknown source files cause an empty response which corresponds with
    // the definition not beeing found.
    if !id.IsValid() {
        {
            rt::temp!(t_3, string);
            BaseJsonAccessor::SetNull(&raw mut response.base.base, {
                string::ctor_0(t_3.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
        }
        {
            rt::temp!(t_4, JsonValue);
            __Cr_function_fn_b67cf::call(writer, {
                JsonValue::ctor_JsonValue_ref(t_4.p(), Message::GetJsonValue(&raw mut response.base));
                t_4.live()
            });
        }
        return;
    }
    let pos: LineAndColumn = {
        let mut t_6 = rt::room!(TextDocumentPositionParams);
        let mut t_5 = rt::room!(JsonPosition);
        let mut t_8 = rt::room!(TextDocumentPositionParams);
        let mut t_7 = rt::room!(JsonPosition);
        LineAndColumn::WithUnknownOffset(
            JsonPosition::line({
                TextDocumentPositionParams::position(&raw mut t_5, {
                    GotoDefinitionRequest::params(&raw mut t_6, request);
                    &raw mut t_6
                });
                &raw mut t_5
            }),
            JsonPosition::character({
                TextDocumentPositionParams::position(&raw mut t_7, {
                    GotoDefinitionRequest::params(&raw mut t_8, request);
                    &raw mut t_8
                });
                &raw mut t_7
            }),
        )
    };
    let mut maybe_definition = LanguageServerData::FindDefinition(id, pos);
    if optional_SourcePosition::__Cr_to_bool_const_85fa2(&raw const maybe_definition) {
        let definition = *optional_SourcePosition::__Cr_op_deref_2d8c7(&raw mut maybe_definition);
        {
            let mut t_9 = rt::room!(Location);
            Location::SetTo(
                {
                    GotoDefinitionResponse::result(&raw mut t_9, &raw mut response);
                    &raw mut t_9
                },
                definition,
            );
        }
    } else {
        {
            rt::temp!(t_10, string);
            BaseJsonAccessor::SetNull(&raw mut response.base.base, {
                string::ctor_0(t_10.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                t_10.live()
            });
        }
    }
    {
        rt::temp!(t_11, JsonValue);
        __Cr_function_fn_b67cf::call(writer, {
            JsonValue::ctor_JsonValue_ref(t_11.p(), Message::GetJsonValue(&raw mut response.base));
            t_11.live()
        });
    }
}

pub unsafe fn HandleChangeWatchedFilesNotification(
    notification: *mut DidChangeWatchedFilesNotification,
    writer: *mut __Cr_function_fn_b67cf,
) {
    // TODO(szuend): Implement updates to the TorqueFile list when create/delete
    //               notifications are received. Currently we simply re-compile.
    RecompileTorqueWithDiagnostics(&mut rt::scoped(__Cr_function_fn_b67cf::new(writer)).0);
}

pub unsafe fn HandleDocumentSymbolRequest(request: *mut DocumentSymbolRequest, writer: *mut __Cr_function_fn_b67cf) {
    let mut response = rt::room!(DocumentSymbolResponse);
    DocumentSymbolResponse::ctor(&raw mut response);
    let _response = rt::guard(&raw mut response);
    DocumentSymbolResponse::set_id(&raw mut response, DocumentSymbolRequest::id(request));
    let id: SourceId = {
        let mut t_2 = rt::room!(DocumentSymbolParams);
        let mut t_1 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::GetSourceId(TextDocumentIdentifier::uri({
            DocumentSymbolParams::textDocument(&raw mut t_1, {
                DocumentSymbolRequest::params(&raw mut t_2, request);
                &raw mut t_2
            });
            &raw mut t_1
        }))
    };
    let range_1: *const vector_Declarable_ptr = LanguageServerData::SymbolsForSourceId(id);
    for symbol in
        rt::each(vector_Declarable_ptr::begin_const(range_1).__i_, vector_Declarable_ptr::end_const(range_1).__i_)
    {
        if Declarable::IsMacro(*symbol) {
            let macro_ = Macro::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, &raw mut response);
            SymbolInformation::set_name(&raw mut info, Callable::ReadableName(macro_ as *const Callable));
            SymbolInformation::set_kind(&raw mut info, kFunction as i32);
            {
                let mut t_3 = rt::room!(Location);
                Location::SetTo(
                    {
                        SymbolInformation::location(&raw mut t_3, &raw mut info);
                        &raw mut t_3
                    },
                    Declarable::Position(macro_ as *const Declarable),
                );
            }
        } else if Declarable::IsBuiltin(*symbol) {
            let builtin = Builtin::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, &raw mut response);
            SymbolInformation::set_name(&raw mut info, Callable::ReadableName(builtin as *const Callable));
            SymbolInformation::set_kind(&raw mut info, kFunction as i32);
            {
                let mut t_4 = rt::room!(Location);
                Location::SetTo(
                    {
                        SymbolInformation::location(&raw mut t_4, &raw mut info);
                        &raw mut t_4
                    },
                    Declarable::Position(builtin as *const Declarable),
                );
            }
        } else if Declarable::IsGenericCallable(*symbol) {
            let generic = GenericCallable::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, &raw mut response);
            SymbolInformation::set_name(
                &raw mut info,
                GenericDeclarable_Callable_ptr_6e9c::name(generic as *const GenericDeclarable_Callable_ptr_6e9c),
            );
            SymbolInformation::set_kind(&raw mut info, kFunction as i32);
            {
                let mut t_5 = rt::room!(Location);
                Location::SetTo(
                    {
                        SymbolInformation::location(&raw mut t_5, &raw mut info);
                        &raw mut t_5
                    },
                    Declarable::Position(generic as *const Declarable),
                );
            }
        } else if Declarable::IsTypeAlias(*symbol) {
            let type_ = TypeAlias::type_(TypeAlias::cast(*symbol));
            let kind: SymbolKind = if TypeBase::IsClassType(type_ as *const TypeBase) { kClass } else { kStruct };
            let mut sym = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut sym, &raw mut response);
            {
                rt::temp!(t_6, string);
                SymbolInformation::set_name(&raw mut sym, {
                    Type::ToString(t_6.p(), type_);
                    t_6.live()
                });
            }
            SymbolInformation::set_kind(&raw mut sym, kind as i32);
            {
                let mut t_7 = rt::room!(Location);
                Location::SetTo(
                    {
                        SymbolInformation::location(&raw mut t_7, &raw mut sym);
                        &raw mut t_7
                    },
                    Declarable::Position(*symbol),
                );
            }
        }
    }
    {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_usize(&mut DocumentSymbolResponse::result_size(&raw mut response))];
    }
    {
        rt::temp!(t_8, JsonValue);
        __Cr_function_fn_b67cf::call(writer, {
            JsonValue::ctor_JsonValue_ref(t_8.p(), Message::GetJsonValue(&raw mut response.base));
            t_8.live()
        });
    }
}

pub unsafe fn HandleMessage(raw_message: *mut JsonValue, writer: *mut __Cr_function_fn_b67cf) {
    let mut request = rt::room!(Request_bool);
    {
        rt::temp!(t_1, JsonValue);
        Request_bool::ctor_JsonValue(&raw mut request, {
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_message);
            t_1.live()
        });
    }
    let _request = rt::guard(&raw mut request);
    // We ignore responses for now. They are matched to requests
    // by id and don't have a method set.
    // TODO(szuend): Implement proper response handling for requests
    //               that originate from the server.
    if !Request_bool::has_method(&raw const request) {
        Logger::Log_i8_array_ref_i32_i8_array_ref(
            c"[info] Unhandled response with id ".as_ptr() as *const [i8; 35],
            &mut Request_bool::id(&raw const request),
            c"\n\n".as_ptr() as *const [i8; 3],
        );
        return;
    }
    let mut method = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(&raw mut method, Request_bool::method(&raw const request));
    let _method = rt::guard(&raw mut method);
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const method, c"initialize".as_ptr()) {
        {
            rt::temp!(t_3, JsonValue);
            rt::temp!(t_2, InitializeRequest);
            rt::temp!(t_4, __Cr_function_fn_b67cf);
            HandleInitializeRequest(
                {
                    InitializeRequest::ctor_JsonValue(t_2.p(), {
                        JsonValue::ctor_JsonValue_ref(t_3.p(), Message::GetJsonValue(&raw mut request.base));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    *t_4.p() = __Cr_function_fn_b67cf::new(writer);
                    t_4.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const method, c"initialized".as_ptr()) {
        HandleInitializedNotification(&mut rt::scoped(__Cr_function_fn_b67cf::new(writer)).0);
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const method, c"torque/fileList".as_ptr()) {
        {
            rt::temp!(t_6, JsonValue);
            rt::temp!(t_5, TorqueFileListNotification);
            rt::temp!(t_7, __Cr_function_fn_b67cf);
            HandleTorqueFileListNotification(
                {
                    TorqueFileListNotification::ctor(t_5.p(), {
                        JsonValue::ctor_JsonValue_ref(t_6.p(), Message::GetJsonValue(&raw mut request.base));
                        t_6.live()
                    });
                    t_5.live()
                },
                {
                    *t_7.p() = __Cr_function_fn_b67cf::new(writer);
                    t_7.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const method, c"textDocument/definition".as_ptr()) {
        {
            rt::temp!(t_9, JsonValue);
            rt::temp!(t_8, GotoDefinitionRequest);
            rt::temp!(t_10, __Cr_function_fn_b67cf);
            HandleGotoDefinitionRequest(
                {
                    GotoDefinitionRequest::ctor_JsonValue(t_8.p(), {
                        JsonValue::ctor_JsonValue_ref(t_9.p(), Message::GetJsonValue(&raw mut request.base));
                        t_9.live()
                    });
                    t_8.live()
                },
                {
                    *t_10.p() = __Cr_function_fn_b67cf::new(writer);
                    t_10.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const method, c"workspace/didChangeWatchedFiles".as_ptr()) {
        {
            rt::temp!(t_12, JsonValue);
            rt::temp!(t_11, DidChangeWatchedFilesNotification);
            rt::temp!(t_13, __Cr_function_fn_b67cf);
            HandleChangeWatchedFilesNotification(
                {
                    DidChangeWatchedFilesNotification::ctor(t_11.p(), {
                        JsonValue::ctor_JsonValue_ref(t_12.p(), Message::GetJsonValue(&raw mut request.base));
                        t_12.live()
                    });
                    t_11.live()
                },
                {
                    *t_13.p() = __Cr_function_fn_b67cf::new(writer);
                    t_13.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const method, c"textDocument/documentSymbol".as_ptr()) {
        {
            rt::temp!(t_15, JsonValue);
            rt::temp!(t_14, DocumentSymbolRequest);
            rt::temp!(t_16, __Cr_function_fn_b67cf);
            HandleDocumentSymbolRequest(
                {
                    DocumentSymbolRequest::ctor_JsonValue(t_14.p(), {
                        JsonValue::ctor_JsonValue_ref(t_15.p(), Message::GetJsonValue(&raw mut request.base));
                        t_15.live()
                    });
                    t_14.live()
                },
                {
                    *t_16.p() = __Cr_function_fn_b67cf::new(writer);
                    t_16.live()
                },
            );
        }
    } else {
        Logger::Log_i8_array_ref_e5db(
            c"[error] Message of type ".as_ptr() as *const [i8; 25],
            &raw const method,
            c" is not handled!\n\n".as_ptr() as *const [i8; 19],
        );
    }
}
