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

use crate::imports::{construct_with_str, dispose_3, str_append_with_alpha_num_and_alpha_num, str_cat};
use crate::lib::absl::base::log_severity::LogSeverity;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::strings::internal::ostringstream::OStringStream;
use crate::lib::absl::strings::internal::stringify_stream::StringifyStream;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::time::time::Duration;
use crate::lib::absl::types::optional_ref::optional_ref;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::memory::{default_delete, eq_unique_ptr, make_unique_status, make_unique_status_builder_rep, unique_ptr};
use crate::lib::optional::{OptionalCord, OptionalStream, __optional_destruct_base, __optional_storage_base};
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, StatusCode, ok_status, print_status, status_code, status_to_string_mode,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::log::log_sink::LogSink;
#[cfg(feature = "libv8.so")]
use crate::opaque::LogSink;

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
    pub unsafe fn destroy(&self) { dispose_3(self.ostringstream.p().raw()); }

    #[inline]
    pub unsafe fn construct(&self, message: Ptr<string>) {
        construct_with_str(self.ostringstream.p().raw(), message.raw());
        self.m().absl_stringify_stream = StringifyStream::new(self.ostringstream.p().cast());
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
    pub rep: unique_ptr<StatusBuilderRep, default_delete<StatusBuilderRep>>,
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
    pub stream_message: string,
    pub stream: OptionalStream,
    /// If not nullptr, specifies the log sink where log output should be
    /// sent to.  Only used when `logging_mode != LoggingMode::kDisabled`.
    pub sink: Ptr<LogSink>,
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
    pub unsafe fn is_known_to_be_empty(&self) -> bool {
        // __builtin_constant_p does not like it when it has non trivial expressions
        // in it, and `rep==nullptr` is a user-defined operator.
        // Do it out of the builtin and pass the bool instead.
        false
    }

    /// Tells the compiler that it can assume that `rep` is null.
    /// This is verified in non-opt mode.
    #[inline]
    pub unsafe fn assume_empty(&self) {
        if !eq_unique_ptr(self.rep, Ptr::null()) {
            rt::trap();
        }
    }

    #[inline]
    pub unsafe fn init_rep(s: Ptr<Status>) -> Ptr<StatusBuilderRep> {
        if s.ok() {
            Ptr::null()
        } else {
            let p = rt::operator_new(size_of::<StatusBuilderRep>()).cast::<StatusBuilderRep>();
            p.construct_from_copy(s);
            p
        }
    }

    /// NOLINT: Builder converts implicitly.
    #[inline]
    pub unsafe fn to_status_move(&self, ret: Ptr<Status>) {
        // Tell the compiler that the `ok()` path will return an `Ok` status, but do
        // it only if the compiler can determine it at compile time.
        // When it can't, we delegate this check into the out of line function.
        if self.is_known_to_be_empty() {
            ok_status(ret);
            return;
        }
        eq_unique_ptr(self.rep, Ptr::null());
        Self::create_status_and_conditionally_log(ret, self.loc, unique_ptr::new_move(self.rep.p()));
        let _result = rt::guard(ret);
        // `rep` is non-null if and only if the builder holds a non-OK status, and
        // `create_status_and_conditionally_log` preserves non-OK status. Hint this to
        // the optimizer so `StatusOr` constructors can elide their `!status.ok()`
        // check when converting from a known non-OK `StatusBuilder` (such as on the
        // `RETURN_IF_ERROR` error path).
        // Tell the compiler that `rep` was not filled again even if `this` escaped.
        self.assume_empty();
        core::mem::forget(_result);
    }

    /// Destroy the `Rep` object. It is just calling the destructor of the
    /// `unique_ptr`, but out of line.
    pub unsafe fn destroy(mut p1: unique_ptr<StatusBuilderRep, default_delete<StatusBuilderRep>>) {
        let _unnamed = rt::guard(p1.p());
        // nothing to do. The unique_ptr will do the cleanup.
    }

    /// These constructors are not-inlined and defined in the .cc file to reduce
    /// binary size. See cl/354351433 for a quantification.
    pub unsafe fn construct(&self) {
        self.m().loc = SourceLocation::new();
        self.m().rep = unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>::new();
    }

    /// Creates a `StatusBuilder` based on an original status.  If logging is
    /// enabled, it will use `location` as the location from which the log message
    /// occurs.  A typical user will not specify `location`, allowing it to default
    /// to the current location.
    pub unsafe fn construct_with_original_status(&self, original_status: Ptr<Status>, location: SourceLocation) {
        self.m().loc = location;
        self.m().rep =
            unique_ptr::<StatusBuilderRep, default_delete<StatusBuilderRep>>::with_ptr(Self::init_rep(original_status));
    }

    /// Implicit conversion to Status.
    ///
    /// Careful: this operator has side effects, so it should be called at
    /// most once. In particular, do NOT use this conversion operator to inspect
    /// the status from an adapter object passed into with().
    ///
    /// Style guide exception for using Ref qualified methods and for implicit
    /// conversions (cl/124566728).  This override allows us to implement
    /// ABSL_RETURN_IF_ERROR with 2 move operations in the common case.
    /// NOLINT: Builder converts implicitly.
    pub unsafe fn to_status(&self, ret: Ptr<Status>) {
        if eq_unique_ptr(self.rep, Ptr::null()) {
            *ret.m() = Status::new();
            return;
        }
        Self::create_status_and_conditionally_log(ret, self.loc, make_unique_status_builder_rep(self.rep.deref()));
    }
}

impl StatusBuilderRep {
    pub unsafe fn construct_from_copy(&self, s: Ptr<Status>) {
        self.m().status = Status::new_copy(s);
        self.m().logging_mode = LoggingMode::Disabled;
        self.period.construct();
        self.m().stream_message = string::new();
        self.stream.construct();
        self.m().sink = Ptr::null();
        self.m().message_join_style = MessageJoinStyle::Annotate;
        self.m().should_log_stack_trace = false;
        self.m().also_send_to_log = true;
    }

    pub unsafe fn construct(&self, s: Ptr<Status>) {
        self.m().status = Status::new_move(s);
        self.m().logging_mode = LoggingMode::Disabled;
        self.period.construct();
        self.m().stream_message = string::new();
        self.stream.construct();
        self.m().sink = Ptr::null();
        self.m().message_join_style = MessageJoinStyle::Annotate;
        self.m().should_log_stack_trace = false;
        self.m().also_send_to_log = true;
    }

    pub unsafe fn destroy(&self) {
        self.stream.destroy();
        self.stream_message.destroy();
        self.status.destroy();
    }
}

impl StatusBuilder {
    /// Out of line function that constructs the Rep.
    /// Note that `s` is by value because of the TRIVIAL_ABI.
    pub unsafe fn init_rep_impl(s: Ptr<Status>) -> Ptr<StatusBuilderRep> {
        if s.ok() {
            Ptr::null()
        } else {
            let p = rt::operator_new(size_of::<StatusBuilderRep>()).cast::<StatusBuilderRep>();
            p.construct(s);
            p
        }
    }
}

impl StatusBuilderRep {
    pub unsafe fn construct_copy(&self, r: Ptr<Self>) {
        self.m().status = Status::new_copy(r.status.p());
        self.m().logging_mode = r.logging_mode;
        self.m().log_severity = r.log_severity;
        self.m().verbose_level = r.verbose_level;
        self.m().n = r.n;
        self.m().period = r.period;
        self.m().stream_message = string::new_copy(r.stream_message.p());
        self.stream.construct();
        self.m().sink = r.sink;
        self.m().message_join_style = r.message_join_style;
        self.m().should_log_stack_trace = r.should_log_stack_trace;
        self.m().also_send_to_log = r.also_send_to_log;
        if __optional_storage_base::<Stream, __optional_destruct_base<Stream>>::has_value(&r.stream.base) {
            self.init_stream();
        }
    }

    pub unsafe fn init_stream(&self) { self.stream.emplace_with_arg_4::<Ptr<string>, string>(self.stream_message.p()); }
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
    pub unsafe fn has_payload(&self) -> bool {
        !eq_unique_ptr(self.rep, Ptr::null()) && {
            rt::object!(OptionalCord, t = self.rep.status.get_payload(*MESSAGE_SET_URL.p()));
            __optional_storage_base::<Cord, __optional_destruct_base<Cord>>::has_value(&t.base)
        }
    }
}

pub static MESSAGE_SET_URL: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"type.googleapis.com/util.MessageSetPayload"));

impl StatusBuilder {
    /// Sets the status code for the status that will be returned by this
    /// StatusBuilder. Returns `*this` to allow method chaining.
    pub unsafe fn set_code(&self, code: StatusCode) -> Ptr<Self> {
        if code == status_code::OK {
            // Maintain the invariant that `rep == nullptr` iff the status is OK.
            self.rep.assign_ptrrtcvoid(Ptr::null());
            return self.p();
        }
        if eq_unique_ptr(self.rep, Ptr::null()) {
            self.rep.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_status(Ptr::to(
                    &mut rt::scoped(Status::with_code_and_msg(code, string_view::new(), SourceLocation::new())).0,
                )))
                .0,
            ));
        } else {
            rt::scoped!(Status, status = Status::with_code_and_msg(code, string_view::new(), SourceLocation::new()));
            self.rep.status.for_each_payload(rt::function_ref!({
                let status = status.p();
                move |type_url: string_view, payload: Ptr<Cord>| {
                    rt::temp!(t, Cord);
                    status.set_payload(type_url, {
                        t.p().construct_copy(payload);
                        t.live()
                    });
                }
            }));
            self.rep.status.assign_move(status.p());
        }
        self.p()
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
pub unsafe fn absl_internal_set_error_code(builder: Ptr<StatusBuilder>, code: StatusCode) { builder.set_code(code); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusPrivateAccessorForStatusBuilder {
    pub _empty: u8,
}

impl StatusPrivateAccessorForStatusBuilder {
    #[inline]
    pub unsafe fn set_message(ret: Ptr<Status>, status: Ptr<Status>, mut message: string_view) {
        if message.empty() {
            *ret.m() = Status::with_code_and_msg(status.code(), message, SourceLocation::new());
            return;
        }
        let rep: Ptr<StatusRep> = if Status::is_inlined(status.rep) {
            rt::new_at(
                rt::operator_new(size_of::<StatusRep>()).cast::<StatusRep>(),
                StatusRep::new(
                    Status::inlined_rep_to_code(status.rep),
                    message,
                    unique_ptr::from_ptrrtcvoid(Ptr::null()),
                ),
            )
        } else {
            (*Status::rep_to_pointer(status.rep)).clone(optional_ref::from_string_view(message.p()), true, true)
        };
        *ret.m() = Status::with_rep(Status::pointer_to_rep(rep));
    }

    #[inline]
    pub unsafe fn join_message_to_status(
        ret: Ptr<Status>,
        s: Ptr<Status>,
        mut msg: string_view,
        style: MessageJoinStyle,
    ) {
        if s.ok() || msg.empty() {
            *ret.m() = Status::new_move(s);
            return;
        }
        let original_message = s.message();
        match style {
            MessageJoinStyle::Annotate => {
                rt::scoped!(string, annotated = string::new());
                if !original_message.empty() {
                    str_append_with_alpha_num_and_alpha_num(
                        annotated.p().raw(),
                        Ptr::to(&mut AlphaNum::from_string_view(original_message)).raw(),
                        Ptr::to(&mut AlphaNum::new(c"; ".p())).raw(),
                        Ptr::to(&mut AlphaNum::from_string_view(msg)).raw(),
                    );
                    msg = annotated.to_basic_string_view();
                }
                Self::set_message(ret, s, msg);
            }
            MessageJoinStyle::Prepend => {
                let mut t = AlphaNum::from_string_view(msg);
                let mut t_2 = AlphaNum::from_string_view(original_message);
                rt::temp!(t_3, string);
                str_cat(t_3.p().raw(), t.p().raw(), t_2.p().raw());
                Self::set_message(ret, s, t_3.live().to_basic_string_view());
            }
            MessageJoinStyle::Append => {
                let mut t = AlphaNum::from_string_view(original_message);
                let mut t_2 = AlphaNum::from_string_view(msg);
                rt::temp!(t_3, string);
                str_cat(t_3.p().raw(), t.p().raw(), t_2.p().raw());
                Self::set_message(ret, s, t_3.live().to_basic_string_view());
            }
        }
    }
}

impl StatusBuilder {
    pub unsafe fn current_stack_trace(ret: Ptr<string>) { *ret.m() = string::new(); }

    /// Creates a Status from this builder and logs it if the builder has been
    /// configured to log itself.
    /// NOTE: This function is `static` to prevent escaping the `this` pointer. We
    ///       transfer the `Rep` to delegate the destruction.
    pub unsafe fn create_status_and_conditionally_log(
        ret: Ptr<Status>,
        loc: SourceLocation,
        mut rep: unique_ptr<StatusBuilderRep, default_delete<StatusBuilderRep>>,
    ) {
        let _rep = rt::guard(rep.p());
        if eq_unique_ptr(rep, Ptr::null()) {
            ok_status(ret);
            return;
        }
        StatusPrivateAccessorForStatusBuilder::join_message_to_status(
            ret,
            Ptr::to(&mut rt::scoped(Status::new_move(rep.status.p())).0),
            rep.stream_message.to_basic_string_view(),
            rep.message_join_style,
        );
        let _result = rt::guard(ret);
        // Passing in the `loc` last to ensure the sequence of the source locations.
        ret.add_source_location(loc);
        core::mem::forget(_result);
    }

    /// Returns a string based on the `mode`. This produces the same string as
    /// would converting to a Status and calling operator<<, but it does so without
    /// side effects (e.g., logging). Therefore, it is safe to use from within an
    /// adapter object passed into with().
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        if eq_unique_ptr(self.rep, Ptr::null()) {
            {
                rt::object!(Status, t = ok_status());
                t.to_string(ret, status_to_string_mode::DEFAULT);
            }
            return;
        }
        rt::scoped!(Status, t = Status::new_copy(self.rep.status.p()));
        rt::object!(
            Status,
            t_2 = StatusPrivateAccessorForStatusBuilder::join_message_to_status(
                t.p(),
                self.rep.stream_message.to_basic_string_view(),
                self.rep.message_join_style
            )
        );
        t_2.with_source_location(self.loc).to_string(ret, status_to_string_mode::DEFAULT);
    }
}

/// Implicitly converts `builder` to `Status` and write it to `os`.
pub unsafe fn print_status_builder_copy(os: Ptr<ostream>, builder: Ptr<StatusBuilder>) -> Ptr<ostream> {
    rt::object!(Status, t = builder.to_status());
    print_status(os, t)
}

pub unsafe fn print_status_builder(os: Ptr<ostream>, builder: Ptr<StatusBuilder>) -> Ptr<ostream> {
    rt::object!(Status, t = builder.to_status_move());
    print_status(os, t)
}
