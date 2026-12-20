// Copyright 2026 The Abseil Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Copyright 2026 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: status_builder.h
// -----------------------------------------------------------------------------
//
// From third_party/abseil-cpp/absl/status/status_builder.cc, third_party/abseil-cpp/absl/status/status_builder.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{
    StrCat, absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7, ctor_string_ptr,
    strings_internal_dtor,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, make_unique_Rep_0, make_unique_Rep_0_Status_ref, op_eq, unique_ptr_Payloads,
    unique_ptr_Rep,
};
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_Cord_0, __optional_move_base_Stream_0, __optional_storage_base_Cord,
    __optional_storage_base_Stream,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_99a9d;
use crate::lib::third_party::abseil_cpp::absl::log::log_sink::LogSink;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::ostringstream::OStringStream;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::stringify_stream::StringifyStream;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::third_party::abseil_cpp::absl::types::optional_ref::optional_ref_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep;
use crate::third_party::abseil_cpp::absl::status::status::{
    InternalError, OkStatus, Status, StatusCode, op_shl_Status_ref, status_code, status_to_string_mode,
};

impl StatusBuilder {
    /// Destroy the `Rep` object. It is just calling the destructor of the
    /// `unique_ptr`, but out of line.
    pub unsafe fn Destroy(mut p1: unique_ptr_Rep) {
        let _unnamed = rt::guard(&raw mut p1);
        // nothing to do. The unique_ptr will do the cleanup.
    }

    /// These constructors are not-inlined and defined in the .cc file to reduce
    /// binary size. See cl/354351433 for a quantification.
    pub unsafe fn ctor(this: *mut Self) {
        (*this).loc_ = SourceLocation::new();
        (*this).rep_ = unique_ptr_Rep::new_157();
    }

    /// Creates a `StatusBuilder` based on an original status.  If logging is
    /// enabled, it will use `location` as the location from which the log message
    /// occurs.  A typical user will not specify `location`, allowing it to default
    /// to the current location.
    pub unsafe fn ctor_Status_ref(this: *mut Self, original_status: *const Status, location: SourceLocation) {
        (*this).loc_ = location;
        (*this).rep_ = unique_ptr_Rep::new_165(Self::InitRep(original_status));
    }

    /// Implicit conversion to Status.
    ///
    /// Careful: this operator has side effects, so it should be called at
    /// most once. In particular, do NOT use this conversion operator to inspect
    /// the status from an adapter object passed into With().
    ///
    /// Style guide exception for using Ref qualified methods and for implicit
    /// conversions (cl/124566728).  This override allows us to implement
    /// ABSL_RETURN_IF_ERROR with 2 move operations in the common case.
    /// NOLINT: Builder converts implicitly.
    pub unsafe fn to_Status_const(ret: *mut Status, this: *const Self) {
        if op_eq::<StatusBuilder_Rep, __Cr_default_delete_b7b17<StatusBuilder_Rep>>(
            (*this).rep_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            *ret = Status::new();
            return;
        }
        Self::CreateStatusAndConditionallyLog(ret, (*this).loc_, make_unique_Rep_0((*this).rep_.op_deref()));
    }
}

impl StatusBuilder_Rep {
    pub unsafe fn absl_ctor_Status_ref_f197f(this: *mut Self, s: *const Status) {
        (*this).status = Status::absl_new_Status_ref_6cf16(s);
        (*this).logging_mode = status_builder_rep_logging_mode::kDisabled;
        Duration::ctor(&raw mut (*this).period);
        <basic_string<i8>>::ctor(&raw mut (*this).stream_message);
        __Cr_optional_695cf::<Stream, __optional_move_base_Stream_0>::ctor(&raw mut (*this).stream);
        (*this).sink = std::ptr::null_mut::<LogSink>();
        (*this).message_join_style = message_join_style::kAnnotate;
        (*this).should_log_stack_trace = false;
        (*this).also_send_to_log = true;
    }

    pub unsafe fn absl_ctor_Status_ref_eebd6(this: *mut Self, s: *mut Status) {
        (*this).status = Status::absl_new_Status_ref_58f20(s);
        (*this).logging_mode = status_builder_rep_logging_mode::kDisabled;
        Duration::ctor(&raw mut (*this).period);
        <basic_string<i8>>::ctor(&raw mut (*this).stream_message);
        __Cr_optional_695cf::<Stream, __optional_move_base_Stream_0>::ctor(&raw mut (*this).stream);
        (*this).sink = std::ptr::null_mut::<LogSink>();
        (*this).message_join_style = message_join_style::kAnnotate;
        (*this).should_log_stack_trace = false;
        (*this).also_send_to_log = true;
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<Stream, __optional_move_base_Stream_0>::__Cr_dtor_a5aea(&raw mut (*this).stream);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stream_message);
        Status::dtor(&raw mut (*this).status);
    }
}

impl StatusBuilder {
    /// Out of line function that constructs the Rep.
    /// Note that `s` is by value because of the TRIVIAL_ABI.
    pub unsafe fn InitRepImpl(s: *mut Status) -> *mut StatusBuilder_Rep {
        if Status::ok(s) {
            std::ptr::null_mut::<StatusBuilder_Rep>()
        } else {
            let p_1 = rt::operator_new(size_of::<StatusBuilder_Rep>()) as *mut StatusBuilder_Rep;
            StatusBuilder_Rep::absl_ctor_Status_ref_eebd6(p_1, s);
            p_1
        }
    }
}

impl StatusBuilder_Rep {
    pub unsafe fn ctor(this: *mut Self, r: *const Self) {
        (*this).status = Status::absl_new_Status_ref_6cf16(&raw const (*r).status);
        (*this).logging_mode = (*r).logging_mode;
        (*this).log_severity = (*r).log_severity;
        (*this).verbose_level = (*r).verbose_level;
        (*this).n = (*r).n;
        (*this).period = (*r).period;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).stream_message, &raw const (*r).stream_message);
        __Cr_optional_695cf::<Stream, __optional_move_base_Stream_0>::ctor(&raw mut (*this).stream);
        (*this).sink = (*r).sink;
        (*this).message_join_style = (*r).message_join_style;
        (*this).should_log_stack_trace = (*r).should_log_stack_trace;
        (*this).also_send_to_log = (*r).also_send_to_log;
        if __optional_storage_base_Stream::__Cr_has_value_const_c7ad7(&raw const (*r).stream.base.base.base.base.base) {
            Self::InitStream(this);
        }
    }

    pub unsafe fn InitStream(this: *mut Self) {
        __Cr_optional_695cf::<Stream, __optional_move_base_Stream_0>::emplace_string_ref_0(
            &raw mut (*this).stream,
            &raw mut (*this).stream_message,
        );
    }
}

impl StatusBuilder {
    /// HasPayload()
    ///
    /// Indicates whether the Status object that will be returned by the
    /// StatusBuilder contains any payloads with a type extending proto2's
    /// `MessageSet`, returning `true` if so. Having a payload does not guarantee
    /// the presence of a payload with a specific type. Note that returning `false`
    /// does not necessarily indicate the absence of a payload, but only the
    /// absence on one which extends `MessageSet`.
    pub unsafe fn HasPayload(this: *const Self) -> bool {
        rt::temp!(t_1, __Cr_optional_695cf<Cord, __optional_move_base_Cord_0>);
        !op_eq::<StatusBuilder_Rep, __Cr_default_delete_b7b17<StatusBuilder_Rep>>(
            (*this).rep_,
            std::ptr::null_mut::<rt::c_void>(),
        ) && __optional_storage_base_Cord::__Cr_has_value_const_c7ad7(
            &raw const (*{
                Status::GetPayload(
                    t_1.p(),
                    &raw const (*(*this).rep_.op_arrow()).status,
                    *StatusBuilder_HasPayload_kMessageSetUrl.p(),
                );
                t_1.live()
            })
            .base
            .base
            .base
            .base
            .base,
        )
    }
}

pub static StatusBuilder_HasPayload_kMessageSetUrl: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"type.googleapis.com/util.MessageSetPayload".as_ptr(),
        __size_: 42,
        _of: std::marker::PhantomData,
    });

impl StatusBuilder {
    /// Sets the status code for the status that will be returned by this
    /// StatusBuilder. Returns `*this` to allow method chaining.
    pub unsafe fn SetCode(this: *mut Self, code: StatusCode) -> *mut Self {
        if code == status_code::kOk {
            // Maintain the invariant that `rep_ == nullptr` iff the status is OK.
            unique_ptr_Rep::__Cr_op_assign_mutrtcvoid_b43ce(&raw mut (*this).rep_, std::ptr::null_mut::<rt::c_void>());
            return this;
        }
        if op_eq::<StatusBuilder_Rep, __Cr_default_delete_b7b17<StatusBuilder_Rep>>(
            (*this).rep_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            unique_ptr_Rep::op_assign_unique_ptr_Rep_ref(
                &raw mut (*this).rep_,
                &mut rt::scoped(make_unique_Rep_0_Status_ref(
                    &mut rt::scoped(Status::new_StatusCode_string_view_SourceLocation(
                        code,
                        basic_string_view::<i8, char_traits_i8>::new(),
                        SourceLocation::new(),
                    ))
                    .0,
                ))
                .0,
            );
        } else {
            let mut status = Status::new_StatusCode_string_view_SourceLocation(
                code,
                basic_string_view::<i8, char_traits_i8>::new(),
                SourceLocation::new(),
            );
            let _status = rt::guard(&raw mut status);
            Status::ForEachPayload(
                &raw const (*(*this).rep_.op_arrow()).status,
                absl_FunctionRef_fn_99a9d::absl_new_Lambda_void_Lambda_ref_111_44822(
                    &mut StatusBuilder_SetCode_Lambda { status: &raw mut status },
                ),
            );
            Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).rep_.op_arrow()).status, &raw mut status);
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusBuilder_SetCode_Lambda {
    pub status: *mut Status,
}

impl StatusBuilder_SetCode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, type_url: basic_string_view<i8, char_traits_i8>, payload: *const Cord) {
        {
            rt::temp!(t_1, Cord);
            Status::SetPayload((*this).status, type_url, {
                Cord::ctor(t_1.p(), payload);
                t_1.live()
            });
        }
    }
}

/// Internal argument-dependent lookup extension point for StatusBuilder.
/// Necessary for allowing StatusBuilder to be open-sourced into Abseil without
/// introducing hard dependencies on non-canonical error spaces or protobuf.
///
/// What we would have preferred here is to just leave
/// StatusBuilder::SetErrorCode() undeclared for OSS users, but defined for
/// internal users. However, C++ doesn't provide a great way to do that directly,
/// since merely omitting a definition still leaves it declared and thus
/// accessible.
///
/// We therefore use this ADL extension point as the closest moral equivalent:
/// this allows use to define a simple shell for the method in OSS, but to
/// prevent its actual usage (via SFINAE) unless this extension point is also
/// defined, which is only the case in our internal libraries.
pub unsafe fn AbslInternalSetErrorCode(builder: *mut StatusBuilder, code: StatusCode) {
    StatusBuilder::SetCode(builder, code);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusPrivateAccessorForStatusBuilder {
    pub _empty: u8,
}

impl StatusPrivateAccessorForStatusBuilder {
    #[inline]
    pub unsafe fn SetMessage(
        ret: *mut Status,
        status: *const Status,
        mut message: basic_string_view<i8, char_traits_i8>,
    ) {
        if message.empty() {
            *ret =
                Status::new_StatusCode_string_view_SourceLocation(Status::code(status), message, SourceLocation::new());
            return;
        }
        let rep: *mut StatusRep = if Status::IsInlined((*status).rep_) {
            let p_1 = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
            StatusRep::ctor(
                p_1,
                Status::InlinedRepToCode((*status).rep_),
                message,
                unique_ptr_Payloads::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
            p_1
        } else {
            StatusRep::Clone_(
                Status::RepToPointer((*status).rep_),
                optional_ref_string_view::new_string_view_ref(&raw mut message),
                true,
                true,
            )
        };
        *ret = Status::new_usize(Status::PointerToRep(rep));
    }

    #[inline]
    pub unsafe fn JoinMessageToStatus(
        ret: *mut Status,
        s: *mut Status,
        mut msg: basic_string_view<i8, char_traits_i8>,
        style: MessageJoinStyle,
    ) {
        if Status::ok(s) || msg.empty() {
            *ret = Status::absl_new_Status_ref_58f20(s);
            return;
        }
        let original_message = Status::message(s);
        match style {
            message_join_style::kAnnotate => {
                rt::local!(annotated, basic_string<i8>);
                <basic_string<i8>>::ctor(annotated);
                let _annotated = rt::guard(annotated);
                if !original_message.empty() {
                    absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
                        annotated,
                        &AlphaNum::new_string_view(original_message),
                        &AlphaNum::new(c"; ".as_ptr()),
                        &AlphaNum::new_string_view(msg),
                    );
                    msg = <basic_string<i8>>::to_string_view(annotated);
                }
                Self::SetMessage(ret, s, msg);
            }
            message_join_style::kPrepend => {
                let mut t_2 = rt::room!(AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                rt::temp!(t_1, basic_string<i8>);
                StrCat(
                    t_1.p(),
                    {
                        t_2 = AlphaNum::new_string_view(msg);
                        &raw const t_2
                    },
                    {
                        t_3 = AlphaNum::new_string_view(original_message);
                        &raw const t_3
                    },
                );
                Self::SetMessage(ret, s, <basic_string<i8>>::to_string_view(t_1.live()));
            }
            message_join_style::kAppend => {
                let mut t_5 = rt::room!(AlphaNum);
                let mut t_6 = rt::room!(AlphaNum);
                rt::temp!(t_4, basic_string<i8>);
                StrCat(
                    t_4.p(),
                    {
                        t_5 = AlphaNum::new_string_view(original_message);
                        &raw const t_5
                    },
                    {
                        t_6 = AlphaNum::new_string_view(msg);
                        &raw const t_6
                    },
                );
                Self::SetMessage(ret, s, <basic_string<i8>>::to_string_view(t_4.live()));
            }
            _ => {
                InternalError(
                    ret,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Unknown MessageJoinStyle".as_ptr(),
                        __size_: 24,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        158,
                        c"../../third_party/abseil-cpp/absl/status/status_builder.cc".as_ptr(),
                    ),
                );
            }
        }
    }
}

impl StatusBuilder {
    pub unsafe fn CurrentStackTrace(ret: *mut basic_string<i8>) { <basic_string<i8>>::ctor(ret); }

    /// Creates a Status from this builder and logs it if the builder has been
    /// configured to log itself.
    /// NOTE: This function is `static` to prevent escaping the `this` pointer. We
    ///       transfer the `Rep` to delegate the destruction.
    pub unsafe fn CreateStatusAndConditionallyLog(ret: *mut Status, loc: SourceLocation, mut rep: unique_ptr_Rep) {
        let _rep = rt::guard(&raw mut rep);
        if op_eq::<StatusBuilder_Rep, __Cr_default_delete_b7b17<StatusBuilder_Rep>>(
            rep,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            OkStatus(ret);
            return;
        }
        StatusPrivateAccessorForStatusBuilder::JoinMessageToStatus(
            ret,
            &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*rep.op_arrow()).status)).0,
            <basic_string<i8>>::to_string_view(&raw const (*rep.op_arrow()).stream_message),
            (*rep.op_arrow()).message_join_style,
        );
        let _result = rt::guard(ret);
        // Passing in the `loc` last to ensure the sequence of the source locations.
        Status::AddSourceLocation(ret, loc);
        core::mem::forget(_result);
    }

    /// Returns a string based on the `mode`. This produces the same string as
    /// would converting to a Status and calling operator<<, but it does so without
    /// side effects (e.g., logging). Therefore, it is safe to use from within an
    /// adapter object passed into With().
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        if op_eq::<StatusBuilder_Rep, __Cr_default_delete_b7b17<StatusBuilder_Rep>>(
            (*this).rep_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t_1, Status);
                OkStatus(t_1.p());
                Status::ToString(ret, t_1.live(), status_to_string_mode::kDefault);
            }
            return;
        }
        {
            rt::temp!(t_3, Status);
            rt::temp!(t_2, Status);
            StatusPrivateAccessorForStatusBuilder::JoinMessageToStatus(
                t_2.p(),
                {
                    *t_3.p() = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).rep_.op_arrow()).status);
                    t_3.live()
                },
                <basic_string<i8>>::to_string_view(&raw const (*(*this).rep_.op_arrow()).stream_message),
                (*(*this).rep_.op_arrow()).message_join_style,
            );
            Status::ToString(
                ret,
                Status::WithSourceLocation(t_2.live(), (*this).loc_),
                status_to_string_mode::kDefault,
            );
        }
    }
}

/// Implicitly converts `builder` to `Status` and write it to `os`.
pub unsafe fn absl_op_shl_ostream_ref_StatusBuilder_ref_ef576(
    os: *mut ostream,
    builder: *const StatusBuilder,
) -> *mut ostream {
    rt::temp!(t_1, Status);
    StatusBuilder::to_Status_const(t_1.p(), builder);
    op_shl_Status_ref(os, t_1.live())
}

pub unsafe fn absl_op_shl_ostream_ref_StatusBuilder_ref_6210b(
    os: *mut ostream,
    builder: *mut StatusBuilder,
) -> *mut ostream {
    rt::temp!(t_1, Status);
    StatusBuilder::to_Status(t_1.p(), builder);
    op_shl_Status_ref(os, t_1.live())
}

/// StatusBuilder's operator<< overloads use an AbslStringifyStream to allow us
/// to use AbslStringify. This wraps (but does not own) an OStringStream, which
/// we use for speed. We bundle them together in Stream here, partly for
/// convenience in StatusBuilder's implementation, and partly to help make sure
/// their lifetimes are managed correctly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stream {
    pub ostringstream_: OStringStream,
    pub absl_stringify_stream_: StringifyStream,
}

impl Stream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { strings_internal_dtor(&raw mut (*this).ostringstream_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, message: *mut basic_string<i8>) {
        ctor_string_ptr(&raw mut (*this).ostringstream_, message);
        (*this).absl_stringify_stream_ = StringifyStream::new(&raw mut (*this).ostringstream_ as *mut ostream);
    }
}

/// Specifies how to join the error message in the original status and any
/// additional message that has been streamed into the builder.
pub type MessageJoinStyle = i32;
pub mod message_join_style {
    pub const kAnnotate: i32 = 0;
    pub const kAppend: i32 = 1;
    pub const kPrepend: i32 = 2;
}

/// Creates a status based on an original_status, but enriched with additional
/// information.  The builder implicitly converts to Status and StatusOr<T>
/// allowing for it to be returned directly.
///
///   StatusBuilder builder(original);
///   builder.SetPayload(proto);
///   builder << "info about error";
///   return builder;
///
/// It provides method chaining to simplify typical usage:
///
///   return StatusBuilder(original)
///       .Log(absl::LogSeverity::kWarning) << "oh no!";
///
/// In more detail:
/// - When the original status is OK, all methods become no-ops and nothing will
///   be logged.
/// - Messages streamed into the status builder are collected into a single
///   additional message string.
/// - The original Status's message and the additional message are joined
///   together when the result status is built.
/// - By default, the messages will be joined as if by `util::Annotate`, which
///   includes a convenience separator between the original message and the
///   additional one.  This behavior can be changed with the `SetAppend()` and
///   `SetPrepend()` methods of the builder.
/// - By default, the result status is not logged.  The `Log` and
///   `EmitStackTrace` methods will cause the builder to log the result status
///   when it is built.
/// - All side effects (like logging or constructing a stack trace) happen when
///   the builder is converted to a status.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusBuilder {
    /// The location to record if this status is logged.
    pub loc_: SourceLocation,
    /// nullptr if the result status will be OK.  Extra fields moved to the heap to
    /// minimize stack space.
    pub rep_: unique_ptr_Rep,
}

impl StatusBuilder {
    /// Returns true if the compiler can determine that the instance is empty. That
    /// is, `rep_ == nullptr`.
    /// A `false` return does not necessarily indicate that it has a rep. It just
    /// can't prove it doesn't.
    #[inline(always)]
    pub unsafe fn IsKnownToBeEmpty(this: *const Self) -> bool {
        // __builtin_constant_p does not like it when it has non trivial expressions
        // in it, and `rep_==nullptr` is a user-defined operator.
        // Do it out of the builtin and pass the bool instead.
        false
    }

    /// Tells the compiler that it can assume that `rep_` is null.
    /// This is verified in non-opt mode.
    #[inline]
    pub unsafe fn AssumeEmpty(this: *const Self) {
        if !op_eq::<StatusBuilder_Rep, __Cr_default_delete_b7b17<StatusBuilder_Rep>>(
            (*this).rep_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::trap();
        }
    }
}

/// Infrequently set builder options, instantiated lazily. This reduces
/// average construction/destruction time (e.g. the `stream` is fairly
/// expensive). Stacks can also be blown if StatusBuilder grows too large.
/// This is primarily an issue for debug builds, which do not necessarily
/// re-use stack space within a function across the sub-scopes used by
/// status macros.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusBuilder_Rep {
    /// The status that the result will be based on.  Can be modified by
    /// SetPayload().
    pub status: Status,
    pub logging_mode: StatusBuilder_Rep_LoggingMode,
    /// The severity level at which the Status should be logged. Note that
    /// `logging_mode == LoggingMode::kVLog` always logs at severity INFO.
    pub log_severity: LogSeverity,
    /// The level at which the Status should be VLOGged.
    /// Only used when `logging_mode == LoggingMode::kVLog`.
    pub verbose_level: i32,
    /// Only log every N invocations.
    /// Only used when `logging_mode == LoggingMode::kLogEveryN`.
    pub n: i32,
    /// Only log once per period.
    /// Only used when `logging_mode == LoggingMode::kLogEveryPeriod`.
    pub period: Duration,
    /// Gathers additional messages added with `<<` for use in the final status.
    pub stream_message: basic_string<i8>,
    pub stream: __Cr_optional_695cf<Stream, __optional_move_base_Stream_0>,
    /// If not nullptr, specifies the log sink where log output should be
    /// sent to.  Only used when `logging_mode != LoggingMode::kDisabled`.
    pub sink: *mut LogSink,
    /// Specifies how to join the message in `status` and `stream`.
    pub message_join_style: MessageJoinStyle,
    /// Whether to log stack trace.  Only used when `logging_mode !=
    /// LoggingMode::kDisabled`.
    pub should_log_stack_trace: bool,
    /// When this is true, will send both to `sink` and will log. When this is
    /// false, will only send to `sink`.
    pub also_send_to_log: bool,
}

pub type StatusBuilder_Rep_LoggingMode = i32;
pub mod status_builder_rep_logging_mode {
    pub const kDisabled: i32 = 0;
    pub const kLog: i32 = 1;
    pub const kVLog: i32 = 2;
    pub const kLogEveryN: i32 = 3;
    pub const kLogEveryPeriod: i32 = 4;
}

impl StatusBuilder {
    #[inline]
    pub unsafe fn InitRep(s: *const Status) -> *mut StatusBuilder_Rep {
        if Status::ok(s) {
            std::ptr::null_mut::<StatusBuilder_Rep>()
        } else {
            let p_1 = rt::operator_new(size_of::<StatusBuilder_Rep>()) as *mut StatusBuilder_Rep;
            StatusBuilder_Rep::absl_ctor_Status_ref_f197f(p_1, s);
            p_1
        }
    }

    /// NOLINT: Builder converts implicitly.
    #[inline]
    pub unsafe fn to_Status(ret: *mut Status, this: *mut Self) {
        // Tell the compiler that the `ok()` path will return an `Ok` status, but do
        // it only if the compiler can determine it at compile time.
        // When it can't, we delegate this check into the out of line function.
        if Self::IsKnownToBeEmpty(this) {
            OkStatus(ret);
            return;
        }
        op_eq::<StatusBuilder_Rep, __Cr_default_delete_b7b17<StatusBuilder_Rep>>(
            (*this).rep_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        Self::CreateStatusAndConditionallyLog(ret, (*this).loc_, unique_ptr_Rep::new(&raw mut (*this).rep_));
        let _result = rt::guard(ret);
        // `rep_` is non-null if and only if the builder holds a non-OK status, and
        // `CreateStatusAndConditionallyLog` preserves non-OK status. Hint this to
        // the optimizer so `StatusOr` constructors can elide their `!status.ok()`
        // check when converting from a known non-OK `StatusBuilder` (such as on the
        // `RETURN_IF_ERROR` error path).
        // Tell the compiler that `rep_` was not filled again even if `this` escaped.
        Self::AssumeEmpty(this);
        core::mem::forget(_result);
    }
}
