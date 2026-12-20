// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/message-handler.cc, src/torque/ls/message-handler.h

use crate::copies::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{cin, cout};
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_SourceFileMap_0};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_da91};
use crate::lib::__utility::pair::pair_const_SourceId_4ea1;
use crate::lib::__vector::vector::{JsonArray, vector_Declarable_ptr, vector_SourceId, vector_TorqueMessage, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::map::{JsonObject, __Cr_op_ne_T_T_c0603, __map_iterator, map_SourceId_5811};
use crate::lib::stdlib::atoi;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::opaque::__value_type_SourceId_e699;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::platform::platform::OS;
use crate::src::torque::ast::GenericCallableDeclaration;
use crate::src::torque::copies::src::base::contextual::ContextualVariable_DiagnosticsFiles_vector_SourceId_top_;
use crate::src::torque::copies::src::base::logging::CmpEQImpl_Enum_Enum;
use crate::src::torque::declarable::{Builtin, Callable, Declarable, GenericCallable, GenericDeclarable, Macro, TypeAlias};
use crate::src::torque::ls::globals::{Logger, TorqueFileList};
use crate::src::torque::ls::json::{JsonValue, SerializeToString};
use crate::src::torque::ls::json_parser::{JsonParserResult, ParseJson};
use crate::src::torque::ls::message::{
    BaseJsonAccessor, Diagnostic, Diagnostic_DiagnosticSeverity, DidChangeWatchedFilesParams,
    DidChangeWatchedFilesRegistrationOptions, DocumentSymbolParams, DocumentSymbolResponse, FileListParams,
    FileSystemWatcher, InitializeParams, InitializeResult, JsonPosition, Location, Message, NestedJsonAccessor,
    PublishDiagnosticsParams, Range, Registration, RegistrationParams, Request, Response, ServerCapabilities,
    SymbolInformation, SymbolKind, TextDocumentIdentifier, TextDocumentPositionParams, TextDocumentSyncOptions, kClass,
    kFunction, kStruct,
};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::{CompileTorque_vector_string_ref, TorqueCompilerOptions, TorqueCompilerResult};
use crate::src::torque::types::{Type, TypeBase};
use crate::src::torque::utils::{TorqueMessage, TorqueMessage_Kind, torque_message_kind};

impl ContextualVariable<DiagnosticsFiles, vector_SourceId> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `ExportedTop()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn base_ExportedTop_10fb9() -> *mut *mut ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId> {
        ContextualVariable_DiagnosticsFiles_vector_SourceId_top_.p()
    }
}

pub static kContentLength: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"Content-Length: "));

pub const kContentLengthSize: usize = size_of::<[i8; 17]>() - 1;

pub static kProtocolLineEnding: rt::Const<*const i8> = rt::Const::new(c"\r\n\r\n".as_ptr());

pub unsafe fn ReadMessage(ret: *mut JsonValue) {
    rt::local!(line, basic_string<i8>);
    <basic_string<i8>>::ctor(line);
    let _line = rt::guard(line);
    getline_i8_char_traits_i8_allocator_i8(cin.p(), line);
    if <basic_string<i8>>::rfind_i8_ptr_usize_const(line, kContentLength.p() as *const i8, usize::MAX) != 0 {
        // Invalid message, we just crash.
        Logger::Log::<41>(c"[fatal] Did not find Content-Length ...\n".as_ptr() as *const [i8; 41]);
        OS::Abort();
    }
    let content_length: i32 = {
        rt::temp!(t_1, basic_string<i8>);
        atoi(<basic_string<i8>>::__Cr_c_str_const_e0295({
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), line, kContentLengthSize, usize::MAX);
            t_1.live()
        }))
    };
    getline_i8_char_traits_i8_allocator_i8(cin.p(), line);
    rt::local!(content, basic_string<i8>);
    <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
        content,
        content_length as usize,
        b' ' as i8,
        rt::zeroed!(allocator<i8>),
    );
    let _content = rt::guard(content);
    istream::read(cin.p(), <basic_string<i8>>::__Cr_op_index_usize_7901d(content, 0), content_length as isize);
    Logger::Log_i8_array_ref_938c(
        c"[incoming] ".as_ptr() as *const [i8; 12],
        content,
        c"\n\n".as_ptr() as *const [i8; 3],
    );
    {
        rt::temp!(t_2, JsonParserResult);
        JsonValue::ctor_JsonValue_ref(
            ret,
            &raw mut (*{
                ParseJson(t_2.p(), content);
                t_2.live()
            })
            .value,
        );
    }
}

pub unsafe fn WriteMessage(message: *mut JsonValue) {
    rt::local!(content, basic_string<i8>);
    SerializeToString(content, message);
    let _content = rt::guard(content);
    Logger::Log_i8_array_ref_938c(
        c"[outgoing] ".as_ptr() as *const [i8; 12],
        content,
        c"\n\n".as_ptr() as *const [i8; 3],
    );
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(cout.p(), kContentLength.p() as *const i8),
            <basic_string<i8>>::__Cr_size_const_a6eef(content),
        ),
        *kProtocolLineEnding.p(),
    );
    ostream::__Cr_op_shl_fn_54236(
        op_shl_i8_char_traits_i8_allocator_i8(cout.p(), content),
        Some(flush_i8_char_traits_i8),
    );
}

pub unsafe fn ResetCompilationErrorDiagnostics(
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    let range_1: *mut vector_SourceId = ContextualVariable::<DiagnosticsFiles, vector_SourceId>::base_Get_b4afa();
    for source in rt::each(vector_SourceId::begin(range_1).__i_, vector_SourceId::end(range_1).__i_) {
        rt::local!(notification, Request<PublishDiagnosticsParams>);
        Request::<PublishDiagnosticsParams>::ls_ctor_2ea12(notification);
        let _notification = rt::guard(notification);
        {
            rt::temp!(t_1, basic_string<i8>);
            Request::<PublishDiagnosticsParams>::ls_set_method_string_ref_69971(notification, {
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"textDocument/publishDiagnostics".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        rt::local!(error_file, basic_string<i8>);
        SourceFileMap::AbsolutePath(error_file, *source);
        let _error_file = rt::guard(error_file);
        {
            let mut t_2 = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_2, notification);
                    &raw mut t_2
                },
                error_file,
            );
        }
        // Trigger empty array creation.
        {
            let mut t_3 = rt::room!(PublishDiagnosticsParams);
            [Use::new::<usize>(&mut PublishDiagnosticsParams::diagnostics_size({
                Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_3, notification);
                &raw mut t_3
            }))];
        }
        {
            rt::temp!(t_4, JsonValue);
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_call_T_const_fdabb(writer, {
                JsonValue::ctor_JsonValue_ref(t_4.p(), Message::GetJsonValue(notification as *mut Message));
                t_4.live()
            });
        }
    }
    vector_SourceId::__Cr_op_assign_T_f66d3(
        ContextualVariable::<DiagnosticsFiles, vector_SourceId>::base_Get_b4afa(),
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
    pub unsafe fn dtor(this: *mut Self) { map_SourceId_5811::__Cr_dtor_ec711(&raw mut (*this).notifications_); }

    #[inline]
    pub unsafe fn AddTorqueMessage(this: *mut Self, message: *const TorqueMessage) {
        if !Self::ShouldAddMessageOfKind(this, (*message).kind) {
            return;
        }
        let id: SourceId =
            if __Cr_optional_15d95::<SourcePosition>::__Cr_to_bool_const_7821f(&raw const (*message).position) {
                (*__Cr_optional_15d95::<SourcePosition>::__Cr_op_arrow_const_ae4a1(&raw const (*message).position))
                    .source
            } else {
                SourceId::Invalid()
            };
        let notification: *mut Request<PublishDiagnosticsParams> = Self::GetOrCreateNotificationForSource(this, id);
        let mut diagnostic = rt::room!(Diagnostic);
        {
            let mut t_1 = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::add_diagnostics(&raw mut diagnostic, {
                Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_1, notification);
                &raw mut t_1
            });
        }
        Diagnostic::set_severity(&raw mut diagnostic, Self::ServerityFor(this, (*message).kind) as i32);
        Diagnostic::set_message(&raw mut diagnostic, &raw const (*message).message);
        {
            rt::temp!(t_2, basic_string<i8>);
            Diagnostic::set_source(&raw mut diagnostic, {
                <basic_string<i8>>::ctor_0(t_2.p(), c"Torque Compiler".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        if __Cr_optional_15d95::<SourcePosition>::__Cr_to_bool_const_7821f(&raw const (*message).position) {
            {
                let mut t_3 = rt::room!(Range);
                Self::PopulateRangeFromSourcePosition(
                    this,
                    {
                        Diagnostic::range(&raw mut t_3, &raw mut diagnostic);
                        &raw mut t_3
                    },
                    __Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_const_b74bd(&raw const (*message).position),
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
    ) -> *mut Request<PublishDiagnosticsParams> {
        let iter: __map_iterator<__tree_iterator_da91> =
            map_SourceId_5811::find_SourceId_ref(&raw mut (*this).notifications_, &raw const id);
        if __Cr_op_ne_T_T_c0603::<
            SourceId,
            Request<PublishDiagnosticsParams>,
            __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
        >(
            iter,
            map_SourceId_5811::end::<__Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>>(
                &raw mut (*this).notifications_,
            ),
        ) {
            return &raw mut (*__map_iterator::<__tree_iterator_da91>::__Cr_op_arrow_const_f7497(&raw const iter))
                .second;
        }
        let notification: *mut Request<PublishDiagnosticsParams> =
            map_SourceId_5811::__Cr_op_index_SourceId_ref_beffe(&raw mut (*this).notifications_, &raw const id);
        {
            rt::temp!(t_1, basic_string<i8>);
            Request::<PublishDiagnosticsParams>::ls_set_method_string_ref_69971(notification, {
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"textDocument/publishDiagnostics".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        let mut file = rt::room!(basic_string<i8>);
        if id.IsValid() {
            SourceFileMap::AbsolutePath(&raw mut file, id);
        } else {
            <basic_string<i8>>::ctor_0(&raw mut file, c"<unknown>".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        let _file = rt::guard(&raw mut file);
        {
            let mut t_2 = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsParams::set_uri(
                {
                    Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_2, notification);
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

pub unsafe fn SendCompilationDiagnostics(
    result: *const TorqueCompilerResult,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(collector, DiagnosticCollector);
    DiagnosticCollector::ctor(collector);
    let _collector = rt::guard(collector);
    // TODO(szuend): Split up messages by SourceId and sort them by line number.
    for message in rt::each(
        vector_TorqueMessage::begin_const(&raw const (*result).messages).__i_,
        vector_TorqueMessage::end_const(&raw const (*result).messages).__i_,
    ) {
        DiagnosticCollector::AddTorqueMessage(collector, message);
    }
    let range_2: *mut map_SourceId_5811 = DiagnosticCollector::notifications(collector);
    let mut begin_2: __map_iterator<__tree_iterator_da91> = map_SourceId_5811::begin::<
        __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    >(range_2);
    let end_2: __map_iterator<__tree_iterator_da91> =
        map_SourceId_5811::end::<__Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>>(range_2);
    while __Cr_op_ne_T_T_c0603::<
        SourceId,
        Request<PublishDiagnosticsParams>,
        __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    >(begin_2, end_2)
    {
        let pair: *mut pair_const_SourceId_4ea1 =
            __map_iterator::<__tree_iterator_da91>::__Cr_op_deref_const_c8ca7(&raw const begin_2);
        let notification = &raw mut (*pair).second;
        {
            rt::temp!(t_1, JsonValue);
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_call_T_const_fdabb(writer, {
                JsonValue::ctor_JsonValue_ref(t_1.p(), Message::GetJsonValue(notification as *mut Message));
                t_1.live()
            });
        }
        // Record all source files for which notifications are sent, so they
        // can be reset before the next compiler run.
        let source = &raw const (*pair).first;
        if (*source).IsValid() {
            vector_SourceId::__Cr_push_back_T_dbd19(
                ContextualVariable::<DiagnosticsFiles, vector_SourceId>::base_Get_b4afa(),
                *source,
            );
        }
        __map_iterator::<__tree_iterator_da91>::op_inc(&raw mut begin_2);
    }
}

pub unsafe fn CompilationFinished(
    result: *mut TorqueCompilerResult,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    LanguageServerData::op_assign(
        ContextualVariable::<LanguageServerData, LanguageServerData>::base_Get_189dd(),
        &raw mut (*result).language_server_data,
    );
    SourceFileMap::op_assign(
        ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8(),
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_deref_6c06b(
            &raw mut (*result).source_file_map,
        ),
    );
    SendCompilationDiagnostics(
        result,
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(writer),
        )
        .0,
    );
}

pub unsafe fn RecompileTorque(writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>) {
    Logger::Log::<34>(c"[info] Start compilation run ...\n".as_ptr() as *const [i8; 34]);
    rt::local!(options, TorqueCompilerOptions);
    TorqueCompilerOptions::ctor(options);
    let _options = rt::guard(options);
    <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).output_directory, rt::EMPTY.as_ptr());
    (*options).collect_language_server_data = true;
    (*options).force_assert_statements = true;
    rt::local!(result, TorqueCompilerResult);
    {
        rt::temp!(t_1, TorqueCompilerOptions);
        CompileTorque_vector_string_ref(
            result,
            ContextualVariable::<TorqueFileList, vector_string>::base_Get_cb21c(),
            {
                TorqueCompilerOptions::ctor_TorqueCompilerOptions_ref(t_1.p(), options);
                t_1.live()
            },
        );
    }
    let _result = rt::guard(result);
    Logger::Log::<37>(c"[info] Finished compilation run ...\n".as_ptr() as *const [i8; 37]);
    {
        rt::temp!(t_2, TorqueCompilerResult);
        rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
        CompilationFinished(
            {
                TorqueCompilerResult::ctor_TorqueCompilerResult_ref(t_2.p(), result);
                t_2.live()
            },
            {
                *t_3.p() =
                    __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(
                        writer,
                    );
                t_3.live()
            },
        );
    }
}

pub unsafe fn RecompileTorqueWithDiagnostics(
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    ResetCompilationErrorDiagnostics(
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(writer),
        )
        .0,
    );
    RecompileTorque(
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(writer),
        )
        .0,
    );
}

pub unsafe fn HandleInitializeRequest(
    request: *mut Request<InitializeParams>,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, Response<InitializeResult>);
    Response::<InitializeResult>::ls_ctor_9f92c(response);
    let _response = rt::guard(response);
    Response::<InitializeResult>::set_id(response, Request::<InitializeParams>::id(request));
    {
        let mut t_3 = rt::room!(InitializeResult);
        let mut t_2 = rt::room!(ServerCapabilities);
        let mut t_1 = rt::room!(TextDocumentSyncOptions);
        ServerCapabilities::textDocumentSync(&raw mut t_1, {
            InitializeResult::capabilities(&raw mut t_2, {
                Response::<InitializeResult>::ls_result_7d116(&raw mut t_3, response);
                &raw mut t_3
            });
            &raw mut t_2
        });
    }
    {
        let mut t_5 = rt::room!(InitializeResult);
        let mut t_4 = rt::room!(ServerCapabilities);
        ServerCapabilities::set_definitionProvider(
            {
                InitializeResult::capabilities(&raw mut t_4, {
                    Response::<InitializeResult>::ls_result_7d116(&raw mut t_5, response);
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
                    Response::<InitializeResult>::ls_result_7d116(&raw mut t_7, response);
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
        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_call_T_const_fdabb(writer, {
            JsonValue::ctor_JsonValue_ref(t_8.p(), Message::GetJsonValue(response as *mut Message));
            t_8.live()
        });
    }
}

pub unsafe fn HandleInitializedNotification(writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>) {
    rt::local!(request, Request<RegistrationParams>);
    Request::<RegistrationParams>::ls_ctor_fd1f4(request);
    let _request = rt::guard(request);
    // TODO(szuend): The language server needs a "global" request id counter.
    Request::<RegistrationParams>::ls_set_id_i32_518b3(request, 2000);
    {
        rt::temp!(t_1, basic_string<i8>);
        Request::<RegistrationParams>::ls_set_method_string_ref_69971(request, {
            <basic_string<i8>>::ctor_0(t_1.p(), c"client/registerCapability".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        });
    }
    let mut reg = rt::room!(Registration);
    {
        let mut t_2 = rt::room!(RegistrationParams);
        RegistrationParams::add_registrations(&raw mut reg, {
            Request::<RegistrationParams>::ls_params_745f4(&raw mut t_2, request);
            &raw mut t_2
        });
    }
    let mut options = rt::room!(DidChangeWatchedFilesRegistrationOptions);
    Registration::registerOptions_a6bc(&raw mut options, &raw mut reg);
    let mut watcher = rt::room!(FileSystemWatcher);
    DidChangeWatchedFilesRegistrationOptions::add_watchers(&raw mut watcher, &raw mut options);
    {
        rt::temp!(t_3, basic_string<i8>);
        FileSystemWatcher::set_globPattern(&raw mut watcher, {
            <basic_string<i8>>::ctor_0(t_3.p(), c"**/*.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            t_3.live()
        });
    }
    FileSystemWatcher::set_kind(&raw mut watcher, FileSystemWatcher::kAll as i32);
    {
        rt::temp!(t_4, basic_string<i8>);
        Registration::set_id(&raw mut reg, {
            <basic_string<i8>>::ctor_0(t_4.p(), c"did-change-id".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        });
    }
    {
        rt::temp!(t_5, basic_string<i8>);
        Registration::set_method(&raw mut reg, {
            <basic_string<i8>>::ctor_0(
                t_5.p(),
                c"workspace/didChangeWatchedFiles".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            t_5.live()
        });
    }
    {
        rt::temp!(t_6, JsonValue);
        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_call_T_const_fdabb(writer, {
            JsonValue::ctor_JsonValue_ref(t_6.p(), Message::GetJsonValue(request as *mut Message));
            t_6.live()
        });
    }
}

pub unsafe fn HandleTorqueFileListNotification(
    notification: *mut Request<FileListParams>,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    let _cmp: bool = {
        let mut t_1 = rt::room!(FileListParams);
        rt::temp!(t_2, basic_string<i8>);
        CmpEQImpl_Enum_Enum(
            (*JsonObject::__Cr_op_index_string_ref_b3dc1(
                NestedJsonAccessor::object({
                    Request::<FileListParams>::ls_params_3a6c8(&raw mut t_1, notification);
                    &raw mut t_1
                } as *mut NestedJsonAccessor),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"files".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            ))
            .tag,
            JsonValue::ARRAY,
        )
    };
    rt::check!(_cmp, V8_Fatal, c"notification.params().object()[\"files\"].tag == JsonValue::ARRAY");
    let files: *mut vector_string = ContextualVariable::<TorqueFileList, vector_string>::base_Get_cb21c();
    Logger::Log::<27>(c"[info] Initial file list:\n".as_ptr() as *const [i8; 27]);
    let range_1: *mut JsonArray = {
        let mut t_3 = rt::room!(FileListParams);
        rt::temp!(t_4, basic_string<i8>);
        JsonValue::ToArray(JsonObject::__Cr_op_index_string_ref_b3dc1(
            NestedJsonAccessor::object({
                Request::<FileListParams>::ls_params_3a6c8(&raw mut t_3, notification);
                &raw mut t_3
            } as *mut NestedJsonAccessor),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"files".as_ptr(), rt::zeroed!(allocator<i8>));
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
        Logger::Log_string_ref::<5, 2>(
            c"    ".as_ptr() as *const [i8; 5],
            JsonValue::ToString(file_json),
            c"\n".as_ptr() as *const [i8; 2],
        );
    }
    RecompileTorqueWithDiagnostics(
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(writer),
        )
        .0,
    );
}

pub unsafe fn HandleGotoDefinitionRequest(
    request: *mut Request<TextDocumentPositionParams>,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, Response<Location>);
    Response::<Location>::ls_ctor_91d6b(response);
    let _response = rt::guard(response);
    Response::<Location>::set_id(response, Request::<TextDocumentPositionParams>::id(request));
    let id: SourceId = {
        let mut t_2 = rt::room!(TextDocumentPositionParams);
        let mut t_1 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::GetSourceId(TextDocumentIdentifier::uri({
            TextDocumentPositionParams::textDocument(&raw mut t_1, {
                Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_2, request);
                &raw mut t_2
            });
            &raw mut t_1
        }))
    };
    // Unknown source files cause an empty response which corresponds with
    // the definition not beeing found.
    if !id.IsValid() {
        {
            rt::temp!(t_3, basic_string<i8>);
            BaseJsonAccessor::SetNull(response as *mut BaseJsonAccessor, {
                <basic_string<i8>>::ctor_0(t_3.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            });
        }
        {
            rt::temp!(t_4, JsonValue);
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_call_T_const_fdabb(writer, {
                JsonValue::ctor_JsonValue_ref(t_4.p(), Message::GetJsonValue(response as *mut Message));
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
                    Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_6, request);
                    &raw mut t_6
                });
                &raw mut t_5
            }),
            JsonPosition::character({
                TextDocumentPositionParams::position(&raw mut t_7, {
                    Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_8, request);
                    &raw mut t_8
                });
                &raw mut t_7
            }),
        )
    };
    let mut maybe_definition: __Cr_optional_15d95<SourcePosition> = LanguageServerData::FindDefinition(id, pos);
    if __Cr_optional_15d95::<SourcePosition>::__Cr_to_bool_const_7821f(&raw const maybe_definition) {
        let definition = *__Cr_optional_15d95::<SourcePosition>::__Cr_op_deref_c7901(&raw mut maybe_definition);
        {
            let mut t_9 = rt::room!(Location);
            Location::SetTo(
                {
                    Response::<Location>::ls_result_544bc(&raw mut t_9, response);
                    &raw mut t_9
                },
                definition,
            );
        }
    } else {
        {
            rt::temp!(t_10, basic_string<i8>);
            BaseJsonAccessor::SetNull(response as *mut BaseJsonAccessor, {
                <basic_string<i8>>::ctor_0(t_10.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            });
        }
    }
    {
        rt::temp!(t_11, JsonValue);
        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_call_T_const_fdabb(writer, {
            JsonValue::ctor_JsonValue_ref(t_11.p(), Message::GetJsonValue(response as *mut Message));
            t_11.live()
        });
    }
}

pub unsafe fn HandleChangeWatchedFilesNotification(
    notification: *mut Request<DidChangeWatchedFilesParams>,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    // TODO(szuend): Implement updates to the TorqueFile list when create/delete
    //               notifications are received. Currently we simply re-compile.
    RecompileTorqueWithDiagnostics(
        &mut rt::scoped(
            __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(writer),
        )
        .0,
    );
}

pub unsafe fn HandleDocumentSymbolRequest(
    request: *mut Request<DocumentSymbolParams>,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(response, DocumentSymbolResponse);
    DocumentSymbolResponse::ctor(response);
    let _response = rt::guard(response);
    DocumentSymbolResponse::set_id(response, Request::<DocumentSymbolParams>::id(request));
    let id: SourceId = {
        let mut t_2 = rt::room!(DocumentSymbolParams);
        let mut t_1 = rt::room!(TextDocumentIdentifier);
        SourceFileMap::GetSourceId(TextDocumentIdentifier::uri({
            DocumentSymbolParams::textDocument(&raw mut t_1, {
                Request::<DocumentSymbolParams>::ls_params_e6254(&raw mut t_2, request);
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
            let macro_: *mut Macro = Macro::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, response);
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
            let builtin: *mut Builtin = Builtin::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, response);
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
            let generic: *mut GenericCallable = GenericCallable::cast(*symbol);
            let mut info = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut info, response);
            SymbolInformation::set_name(
                &raw mut info,
                GenericDeclarable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                    generic as *const GenericDeclarable<*mut Callable, *mut GenericCallableDeclaration>,
                ),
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
            let type_: *const Type = TypeAlias::type_(TypeAlias::cast(*symbol));
            let kind: SymbolKind = if TypeBase::IsClassType(type_ as *const TypeBase) { kClass } else { kStruct };
            let mut sym = rt::room!(SymbolInformation);
            DocumentSymbolResponse::add_result(&raw mut sym, response);
            {
                rt::temp!(t_6, basic_string<i8>);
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
    // Trigger empty array creation in case no symbols were found.
    {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<usize>(&mut DocumentSymbolResponse::result_size(response))];
    }
    {
        rt::temp!(t_8, JsonValue);
        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_call_T_const_fdabb(writer, {
            JsonValue::ctor_JsonValue_ref(t_8.p(), Message::GetJsonValue(response as *mut Message));
            t_8.live()
        });
    }
}

pub unsafe fn HandleMessage(
    raw_message: *mut JsonValue,
    writer: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>,
) {
    rt::local!(request, Request<bool>);
    {
        rt::temp!(t_1, JsonValue);
        Request::<bool>::ls_ctor_JsonValue_07e95(request, {
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_message);
            t_1.live()
        });
    }
    let _request = rt::guard(request);
    // We ignore responses for now. They are matched to requests
    // by id and don't have a method set.
    // TODO(szuend): Implement proper response handling for requests
    //               that originate from the server.
    if !Request::<bool>::has_method(request) {
        Logger::Log_i8_array_ref_i32_i8_array_ref(
            c"[info] Unhandled response with id ".as_ptr() as *const [i8; 35],
            &mut Request::<bool>::id(request),
            c"\n\n".as_ptr() as *const [i8; 3],
        );
        return;
    }
    rt::local!(method, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(method, Request::<bool>::ls_method_const_fdad9(request));
    let _method = rt::guard(method);
    if op_eq_i8_char_traits_i8_allocator_i8(method, c"initialize".as_ptr()) {
        {
            rt::temp!(t_3, JsonValue);
            rt::temp!(t_2, Request<InitializeParams>);
            rt::temp!(t_4, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            HandleInitializeRequest(
                {
                    Request::<InitializeParams>::ls_ctor_JsonValue_1b6d8(t_2.p(), {
                        JsonValue::ctor_JsonValue_ref(t_3.p(), Message::GetJsonValue(request as *mut Message));
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    *t_4.p() =
                        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(
                            writer,
                        );
                    t_4.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(method, c"initialized".as_ptr()) {
        HandleInitializedNotification(
            &mut rt::scoped(
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(writer),
            )
            .0,
        );
    } else if op_eq_i8_char_traits_i8_allocator_i8(method, c"torque/fileList".as_ptr()) {
        {
            rt::temp!(t_6, JsonValue);
            rt::temp!(t_5, Request<FileListParams>);
            rt::temp!(t_7, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            HandleTorqueFileListNotification(
                {
                    Request::<FileListParams>::ls_ctor_JsonValue_e2295(t_5.p(), {
                        JsonValue::ctor_JsonValue_ref(t_6.p(), Message::GetJsonValue(request as *mut Message));
                        t_6.live()
                    });
                    t_5.live()
                },
                {
                    *t_7.p() =
                        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(
                            writer,
                        );
                    t_7.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(method, c"textDocument/definition".as_ptr()) {
        {
            rt::temp!(t_9, JsonValue);
            rt::temp!(t_8, Request<TextDocumentPositionParams>);
            rt::temp!(t_10, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            HandleGotoDefinitionRequest(
                {
                    Request::<TextDocumentPositionParams>::ls_ctor_JsonValue_24529(t_8.p(), {
                        JsonValue::ctor_JsonValue_ref(t_9.p(), Message::GetJsonValue(request as *mut Message));
                        t_9.live()
                    });
                    t_8.live()
                },
                {
                    *t_10.p() =
                        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(
                            writer,
                        );
                    t_10.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(method, c"workspace/didChangeWatchedFiles".as_ptr()) {
        {
            rt::temp!(t_12, JsonValue);
            rt::temp!(t_11, Request<DidChangeWatchedFilesParams>);
            rt::temp!(t_13, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            HandleChangeWatchedFilesNotification(
                {
                    Request::<DidChangeWatchedFilesParams>::ls_ctor_JsonValue_de156(t_11.p(), {
                        JsonValue::ctor_JsonValue_ref(t_12.p(), Message::GetJsonValue(request as *mut Message));
                        t_12.live()
                    });
                    t_11.live()
                },
                {
                    *t_13.p() =
                        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(
                            writer,
                        );
                    t_13.live()
                },
            );
        }
    } else if op_eq_i8_char_traits_i8_allocator_i8(method, c"textDocument/documentSymbol".as_ptr()) {
        {
            rt::temp!(t_15, JsonValue);
            rt::temp!(t_14, Request<DocumentSymbolParams>);
            rt::temp!(t_16, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            HandleDocumentSymbolRequest(
                {
                    Request::<DocumentSymbolParams>::ls_ctor_JsonValue_cb954(t_14.p(), {
                        JsonValue::ctor_JsonValue_ref(t_15.p(), Message::GetJsonValue(request as *mut Message));
                        t_15.live()
                    });
                    t_14.live()
                },
                {
                    *t_16.p() =
                        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_new_function_fn_ref_6707f(
                            writer,
                        );
                    t_16.live()
                },
            );
        }
    } else {
        Logger::Log_string_ref::<25, 19>(
            c"[error] Message of type ".as_ptr() as *const [i8; 25],
            method,
            c" is not handled!\n\n".as_ptr() as *const [i8; 19],
        );
    }
}

/// A list of source Ids for which the LS provided diagnostic information
/// after the last compile. The LS is responsible for syncing diagnostic
/// information with the client. Before updated information can be sent,
/// old diagnostic messages have to be reset.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiagnosticsFiles {
    pub _empty: u8,
}
