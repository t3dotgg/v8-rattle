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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::fast::scope::Call;
use crate::imports::{construct_with_str, destroy_4, str_append_with_b_and_c, str_cat};
use crate::lib::absl::base::log_severity::LogSeverity;
use crate::lib::absl::functional::function_ref::FunctionRef_17;
use crate::lib::absl::log::log_sink::LogSink;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::internal::ostringstream::OStringStream;
use crate::lib::absl::strings::internal::stringify_stream::StringifyStream;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::time::Duration;
use crate::lib::absl::types::optional_ref::optional_ref;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrPayloads, UniquePtrStatusBuilderRep, default_delete, eq_unique_ptr, make_unique_status,
    make_unique_status_builder_rep,
};
use crate::lib::optional::{
    OptionalMoveBaseCord, OptionalMoveBaseStream, OptionalStorageBaseCord, OptionalStorageBaseStream, optional_2,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, StatusCode, ok_status, print_status, status_to_string_mode,
};

/// StatusBuilder's operator<< overloads use an AbslStringifyStream to allow us
/// to use AbslStringify. This wraps (but does not own) an OStringStream, which
/// we use for speed. We bundle them together in Stream here, partly for
/// convenience in StatusBuilder's implementation, and partly to help make sure
/// their lifetimes are managed correctly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stream {
    pub ostringstream: OStringStream,
    pub absl_stringify_stream: StringifyStream,
}

impl Stream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { destroy_4(&raw mut (*this).ostringstream); }
}

impl Destroy<(), (), (), 0, 0, 0> for Stream {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Stream::destroy(this) }
}

impl Stream {
    #[inline]
    pub unsafe fn construct(this: *mut Self, message: *mut basic_string<i8>) {
        construct_with_str(&raw mut (*this).ostringstream, message);
        (*this).absl_stringify_stream = StringifyStream::new(&raw mut (*this).ostringstream as *mut basic_ostream);
    }
}

/// Specifies how to join the error message in the original status and any
/// additional message that has been streamed into the builder.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MessageJoinStyle {
    Annotate,
    Append,
    Prepend,
}

/// Creates a status based on an original_status, but enriched with additional
/// information.  The builder implicitly converts to Status and StatusOr<T>
/// allowing for it to be returned directly.
///
///   StatusBuilder builder(original);
///   builder.set_payload(proto);
///   builder << "info about error";
///   return builder;
///
/// It provides method chaining to simplify typical usage:
///
///   return StatusBuilder(original)
///       .Log(absl::LogSeverity::WARNING) << "oh no!";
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
    pub loc: SourceLocation,
    /// nullptr if the result status will be OK.  Extra fields moved to the heap to
    /// minimize stack space.
    pub rep: UniquePtrStatusBuilderRep,
}

/// Infrequently set builder options, instantiated lazily. This reduces
/// average construction/destruction time (e.g. the `stream` is fairly
/// expensive). Stacks can also be blown if StatusBuilder grows too large.
/// This is primarily an issue for debug builds, which do not necessarily
/// re-use stack space within a function across the sub-scopes used by
/// status macros.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusBuilderRep {
    /// The status that the result will be based on.  Can be modified by
    /// set_payload().
    pub status: Status,
    pub logging_mode: LoggingMode,
    /// The severity level at which the Status should be logged. Note that
    /// `logging_mode == LoggingMode::VLog` always logs at severity INFO.
    pub log_severity: LogSeverity,
    /// The level at which the Status should be VLOGged.
    /// Only used when `logging_mode == LoggingMode::VLog`.
    pub verbose_level: i32,
    /// Only log every N invocations.
    /// Only used when `logging_mode == LoggingMode::LogEveryN`.
    pub n: i32,
    /// Only log once per period.
    /// Only used when `logging_mode == LoggingMode::LogEveryPeriod`.
    pub period: Duration,
    /// Gathers additional messages added with `<<` for use in the final status.
    pub stream_message: basic_string<i8>,
    pub stream: optional_2<Stream, OptionalMoveBaseStream>,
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

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoggingMode {
    Disabled,
    Log,
    VLog,
    LogEveryN,
    LogEveryPeriod,
}

impl StatusBuilder {
    /// Returns true if the compiler can determine that the instance is empty. That
    /// is, `rep == nullptr`.
    /// A `false` return does not necessarily indicate that it has a rep. It just
    /// can't prove it doesn't.
    #[inline(always)]
    pub unsafe fn is_known_to_be_empty(this: *const Self) -> bool {
        // __builtin_constant_p does not like it when it has non trivial expressions
        // in it, and `rep==nullptr` is a user-defined operator.
        // Do it out of the builtin and pass the bool instead.
        false
    }

    /// Tells the compiler that it can assume that `rep` is null.
    /// This is verified in non-opt mode.
    #[inline]
    pub unsafe fn assume_empty(this: *const Self) {
        if !eq_unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>(
            (*this).rep,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::trap();
        }
    }

    #[inline]
    pub unsafe fn init_rep(s: *const Status) -> *mut StatusBuilderRep {
        if Status::ok(s) {
            std::ptr::null_mut::<StatusBuilderRep>()
        } else {
            let p = rt::operator_new(size_of::<StatusBuilderRep>()) as *mut StatusBuilderRep;
            StatusBuilderRep::construct(p, s);
            p
        }
    }

    /// NOLINT: Builder converts implicitly.
    #[inline]
    pub unsafe fn to_status(ret: *mut Status, this: *mut Self) {
        // Tell the compiler that the `ok()` path will return an `Ok` status, but do
        // it only if the compiler can determine it at compile time.
        // When it can't, we delegate this check into the out of line function.
        if Self::is_known_to_be_empty(this) {
            ok_status(ret);
            return;
        }
        eq_unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>(
            (*this).rep,
            std::ptr::null_mut::<rt::c_void>(),
        );
        Self::create_status_and_conditionally_log(
            ret,
            (*this).loc,
            UniquePtrStatusBuilderRep::new_move(&raw mut (*this).rep),
        );
        let _result = rt::guard(ret);
        // `rep` is non-null if and only if the builder holds a non-OK status, and
        // `create_status_and_conditionally_log` preserves non-OK status. Hint this to
        // the optimizer so `StatusOr` constructors can elide their `!status.ok()`
        // check when converting from a known non-OK `StatusBuilder` (such as on the
        // `RETURN_IF_ERROR` error path).
        // Tell the compiler that `rep` was not filled again even if `this` escaped.
        Self::assume_empty(this);
        core::mem::forget(_result);
    }

    /// Destroy the `Rep` object. It is just calling the destructor of the
    /// `unique_ptr`, but out of line.
    pub unsafe fn destroy(mut p1: UniquePtrStatusBuilderRep) {
        let _unnamed = rt::guard(&raw mut p1);
        // nothing to do. The unique_ptr will do the cleanup.
    }

    /// These constructors are not-inlined and defined in the .cc file to reduce
    /// binary size. See cl/354351433 for a quantification.
    pub unsafe fn construct(this: *mut Self) {
        (*this).loc = SourceLocation::new();
        (*this).rep = UniquePtrStatusBuilderRep::new();
    }

    /// Creates a `StatusBuilder` based on an original status.  If logging is
    /// enabled, it will use `location` as the location from which the log message
    /// occurs.  A typical user will not specify `location`, allowing it to default
    /// to the current location.
    pub unsafe fn construct_with_original_status(
        this: *mut Self,
        original_status: *const Status,
        location: SourceLocation,
    ) {
        (*this).loc = location;
        (*this).rep = UniquePtrStatusBuilderRep::with_p(Self::init_rep(original_status));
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
    pub unsafe fn to_status_const(ret: *mut Status, this: *const Self) {
        if eq_unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>(
            (*this).rep,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            *ret = Status::new();
            return;
        }
        Self::create_status_and_conditionally_log(
            ret,
            (*this).loc,
            make_unique_status_builder_rep((*this).rep.deref()),
        );
    }
}

impl StatusBuilderRep {
    pub unsafe fn construct(this: *mut Self, s: *const Status) {
        (*this).status = Status::new_copy(s);
        (*this).logging_mode = LoggingMode::Disabled;
        Duration::construct(&raw mut (*this).period);
        <basic_string<i8>>::construct(&raw mut (*this).stream_message);
        optional_2::<Stream, OptionalMoveBaseStream>::construct(&raw mut (*this).stream);
        (*this).sink = std::ptr::null_mut::<LogSink>();
        (*this).message_join_style = MessageJoinStyle::Annotate;
        (*this).should_log_stack_trace = false;
        (*this).also_send_to_log = true;
    }

    pub unsafe fn construct_from_move(this: *mut Self, s: *mut Status) {
        (*this).status = Status::new_move(s);
        (*this).logging_mode = LoggingMode::Disabled;
        Duration::construct(&raw mut (*this).period);
        <basic_string<i8>>::construct(&raw mut (*this).stream_message);
        optional_2::<Stream, OptionalMoveBaseStream>::construct(&raw mut (*this).stream);
        (*this).sink = std::ptr::null_mut::<LogSink>();
        (*this).message_join_style = MessageJoinStyle::Annotate;
        (*this).should_log_stack_trace = false;
        (*this).also_send_to_log = true;
    }

    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<Stream, OptionalMoveBaseStream>::destroy(&raw mut (*this).stream);
        <basic_string<i8>>::destroy(&raw mut (*this).stream_message);
        Status::destroy(&raw mut (*this).status);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for StatusBuilderRep {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StatusBuilderRep::destroy(this) }
}

impl StatusBuilder {
    /// Out of line function that constructs the Rep.
    /// Note that `s` is by value because of the TRIVIAL_ABI.
    pub unsafe fn init_rep_impl(s: *mut Status) -> *mut StatusBuilderRep {
        if Status::ok(s) {
            std::ptr::null_mut::<StatusBuilderRep>()
        } else {
            let p = rt::operator_new(size_of::<StatusBuilderRep>()) as *mut StatusBuilderRep;
            StatusBuilderRep::construct_from_move(p, s);
            p
        }
    }
}

impl StatusBuilderRep {
    pub unsafe fn construct_copy(this: *mut Self, r: *const Self) {
        (*this).status = Status::new_copy(&raw const (*r).status);
        (*this).logging_mode = (*r).logging_mode;
        (*this).log_severity = (*r).log_severity;
        (*this).verbose_level = (*r).verbose_level;
        (*this).n = (*r).n;
        (*this).period = (*r).period;
        <basic_string<i8>>::construct_copy(&raw mut (*this).stream_message, &raw const (*r).stream_message);
        optional_2::<Stream, OptionalMoveBaseStream>::construct(&raw mut (*this).stream);
        (*this).sink = (*r).sink;
        (*this).message_join_style = (*r).message_join_style;
        (*this).should_log_stack_trace = (*r).should_log_stack_trace;
        (*this).also_send_to_log = (*r).also_send_to_log;
        if OptionalStorageBaseStream::has_value_2(&raw const (*r).stream.base.base.base.base.base) {
            Self::init_stream(this);
        }
    }

    pub unsafe fn init_stream(this: *mut Self) {
        optional_2::<Stream, OptionalMoveBaseStream>::emplace_string_ref(
            &raw mut (*this).stream,
            &raw mut (*this).stream_message,
        );
    }
}

impl StatusBuilder {
    /// has_payload()
    ///
    /// Indicates whether the Status object that will be returned by the
    /// StatusBuilder contains any payloads with a type extending proto2's
    /// `MessageSet`, returning `true` if so. Having a payload does not guarantee
    /// the presence of a payload with a specific type. Note that returning `false`
    /// does not necessarily indicate the absence of a payload, but only the
    /// absence on one which extends `MessageSet`.
    pub unsafe fn has_payload(this: *const Self) -> bool {
        rt::temp!(t, optional_2<Cord, OptionalMoveBaseCord>);
        !eq_unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>(
            (*this).rep,
            std::ptr::null_mut::<rt::c_void>(),
        ) && OptionalStorageBaseCord::has_value_2(
            &raw const (*{
                Status::get_payload(t.p(), &raw const (*(*this).rep.arrow()).status, *MESSAGE_SET_URL.p());
                t.live()
            })
            .base
            .base
            .base
            .base
            .base,
        )
    }
}

pub static MESSAGE_SET_URL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"type.googleapis.com/util.MessageSetPayload".as_ptr(),
        __size: 42,
        _of: std::marker::PhantomData,
    });

impl StatusBuilder {
    /// Sets the status code for the status that will be returned by this
    /// StatusBuilder. Returns `*this` to allow method chaining.
    pub unsafe fn set_code(this: *mut Self, code: StatusCode) -> *mut Self {
        if matches!(code, StatusCode::Ok) {
            // Maintain the invariant that `rep == nullptr` iff the status is OK.
            UniquePtrStatusBuilderRep::assign_mutrtcvoid_mutrtcvoid(
                &raw mut (*this).rep,
                std::ptr::null_mut::<rt::c_void>(),
            );
            return this;
        }
        if eq_unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>(
            (*this).rep,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            UniquePtrStatusBuilderRep::assign_move_unique_ptr_move(
                &raw mut (*this).rep,
                &mut rt::scoped(make_unique_status(
                    &mut rt::scoped(Status::with_code_and_msg(
                        code,
                        basic_string_view::<i8, CharTraitsI8>::new(),
                        SourceLocation::new(),
                    ))
                    .0,
                ))
                .0,
            );
        } else {
            rt::scoped!(
                Status,
                status = Status::with_code_and_msg(
                    code,
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    SourceLocation::new()
                )
            );
            Status::for_each_payload(
                &raw const (*(*this).rep.arrow()).status,
                FunctionRef_17::new::<*mut SetCodeClosure, SetCodeClosure>(&mut SetCodeClosure {
                    status: &raw mut status,
                }),
            );
            Status::assign_move(&raw mut (*(*this).rep.arrow()).status, &raw mut status);
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCodeClosure {
    pub status: *mut Status,
}

impl SetCodeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, type_url: basic_string_view<i8, CharTraitsI8>, payload: *const Cord) {
        {
            rt::temp!(t, Cord);
            Status::set_payload((*this).status, type_url, {
                Cord::construct_copy(t.p(), payload);
                t.live()
            });
        }
    }
}

impl Call<basic_string_view<i8, CharTraitsI8>, *const Cord> for SetCodeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, type_url: basic_string_view<i8, CharTraitsI8>, payload: *const Cord) {
        SetCodeClosure::call(this, type_url, payload)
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
pub unsafe fn absl_internal_set_error_code(builder: *mut StatusBuilder, code: StatusCode) {
    StatusBuilder::set_code(builder, code);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusPrivateAccessorForStatusBuilder {
    pub _empty: u8,
}

impl StatusPrivateAccessorForStatusBuilder {
    #[inline]
    pub unsafe fn set_message(
        ret: *mut Status,
        status: *const Status,
        mut message: basic_string_view<i8, CharTraitsI8>,
    ) {
        if message.empty() {
            *ret = Status::with_code_and_msg(Status::code(status), message, SourceLocation::new());
            return;
        }
        let rep: *mut StatusRep = if Status::is_inlined((*status).rep) {
            let p = rt::operator_new(size_of::<StatusRep>()) as *mut StatusRep;
            StatusRep::construct(
                p,
                Status::inlined_rep_to_code((*status).rep),
                message,
                UniquePtrPayloads::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
            p
        } else {
            StatusRep::clone(
                Status::rep_to_pointer((*status).rep),
                optional_ref::from_string_view(&raw mut message),
                true,
                true,
            )
        };
        *ret = Status::with_rep(Status::pointer_to_rep(rep));
    }

    #[inline]
    pub unsafe fn join_message_to_status(
        ret: *mut Status,
        s: *mut Status,
        mut msg: basic_string_view<i8, CharTraitsI8>,
        style: MessageJoinStyle,
    ) {
        if Status::ok(s) || msg.empty() {
            *ret = Status::new_move(s);
            return;
        }
        let original_message = Status::message(s);
        match style {
            MessageJoinStyle::Annotate => {
                rt::object!(basic_string<i8>, annotated = <basic_string<i8>>::construct());
                if !original_message.empty() {
                    str_append_with_b_and_c(
                        annotated,
                        &AlphaNum::from_string_view(original_message),
                        &AlphaNum::new(c"; ".as_ptr()),
                        &AlphaNum::from_string_view(msg),
                    );
                    msg = <basic_string<i8>>::to_string_view(annotated);
                }
                Self::set_message(ret, s, msg);
            }
            MessageJoinStyle::Prepend => {
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                rt::temp!(t_3, basic_string<i8>);
                str_cat(
                    t_3.p(),
                    {
                        t = AlphaNum::from_string_view(msg);
                        &raw const t
                    },
                    {
                        t_2 = AlphaNum::from_string_view(original_message);
                        &raw const t_2
                    },
                );
                Self::set_message(ret, s, <basic_string<i8>>::to_string_view(t_3.live()));
            }
            MessageJoinStyle::Append => {
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                rt::temp!(t_3, basic_string<i8>);
                str_cat(
                    t_3.p(),
                    {
                        t = AlphaNum::from_string_view(original_message);
                        &raw const t
                    },
                    {
                        t_2 = AlphaNum::from_string_view(msg);
                        &raw const t_2
                    },
                );
                Self::set_message(ret, s, <basic_string<i8>>::to_string_view(t_3.live()));
            }
        }
    }
}

impl StatusBuilder {
    pub unsafe fn current_stack_trace(ret: *mut basic_string<i8>) { <basic_string<i8>>::construct(ret); }

    /// Creates a Status from this builder and logs it if the builder has been
    /// configured to log itself.
    /// NOTE: This function is `static` to prevent escaping the `this` pointer. We
    ///       transfer the `Rep` to delegate the destruction.
    pub unsafe fn create_status_and_conditionally_log(
        ret: *mut Status,
        loc: SourceLocation,
        mut rep: UniquePtrStatusBuilderRep,
    ) {
        let _rep = rt::guard(&raw mut rep);
        if eq_unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>(rep, std::ptr::null_mut::<rt::c_void>())
        {
            ok_status(ret);
            return;
        }
        StatusPrivateAccessorForStatusBuilder::join_message_to_status(
            ret,
            &mut rt::scoped(Status::new_move(&raw mut (*rep.arrow()).status)).0,
            <basic_string<i8>>::to_string_view(&raw const (*rep.arrow()).stream_message),
            (*rep.arrow()).message_join_style,
        );
        let _result = rt::guard(ret);
        // Passing in the `loc` last to ensure the sequence of the source locations.
        Status::add_source_location(ret, loc);
        core::mem::forget(_result);
    }

    /// Returns a string based on the `mode`. This produces the same string as
    /// would converting to a Status and calling operator<<, but it does so without
    /// side effects (e.g., logging). Therefore, it is safe to use from within an
    /// adapter object passed into With().
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        if eq_unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>(
            (*this).rep,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, Status);
                ok_status(t.p());
                Status::to_string(ret, t.live(), status_to_string_mode::DEFAULT);
            }
            return;
        }
        {
            rt::temp!(t, Status);
            rt::temp!(t_2, Status);
            StatusPrivateAccessorForStatusBuilder::join_message_to_status(
                t_2.p(),
                {
                    *t.p() = Status::new_copy(&raw const (*(*this).rep.arrow()).status);
                    t.live()
                },
                <basic_string<i8>>::to_string_view(&raw const (*(*this).rep.arrow()).stream_message),
                (*(*this).rep.arrow()).message_join_style,
            );
            Status::to_string(
                ret,
                Status::with_source_location(t_2.live(), (*this).loc),
                status_to_string_mode::DEFAULT,
            );
        }
    }
}

/// Implicitly converts `builder` to `Status` and write it to `os`.
pub unsafe fn print_status_builder(os: *mut basic_ostream, builder: *const StatusBuilder) -> *mut basic_ostream {
    rt::temp!(t, Status);
    StatusBuilder::to_status_const(t.p(), builder);
    print_status(os, t.live())
}

pub unsafe fn print_status_builder_move(os: *mut basic_ostream, builder: *mut StatusBuilder) -> *mut basic_ostream {
    rt::temp!(t, Status);
    StatusBuilder::to_status(t.p(), builder);
    print_status(os, t.live())
}
