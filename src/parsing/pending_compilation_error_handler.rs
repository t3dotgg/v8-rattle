// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/pending-compilation-error-handler.cc, src/parsing/pending-compilation-error-handler.h

use crate::include::v8_isolate;
use crate::include::v8_maybe::New;
use crate::lib::forward_list::{forward_list, ne, ne_message_details};
use crate::lib::string_view::string_view;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory, Internalize};
use crate::src::base::logging::unreachable;
use crate::src::base::vector::vector_of_with_size;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{MessageFormatter, MessageHandler, MessageLocation};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::js_objects::{JSMessageObject, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::string::String;
use crate::src::parsing::parser_base::ReportMessageAtWithStartPosition;
use rt::{Place as _, Ptr, Text as _};

/// Helper class for handling pending compilation errors consistently in various
/// compilation phases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingCompilationErrorHandler {
    pub has_pending_error: bool,
    pub stack_overflow: bool,
    pub unidentifiable_error: bool,
    pub error_details: MessageDetails,
    pub warning_messages: forward_list<MessageDetails>,
}

impl PendingCompilationErrorHandler {
    #[inline]
    pub unsafe fn destroy(&self) { self.warning_messages.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageDetails {
    pub start_position: i32,
    pub end_position: i32,
    pub message: MessageTemplate,
    pub args: [MessageArgument; MessageDetails::MAX_ARGUMENT_COUNT as usize],
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MessageDetailsType {
    None,
    AstRawString,
    ConstCharString,
    MainThreadHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageArgument {
    pub ast_string: Ptr<AstRawString>,
    pub type_: MessageDetailsType,
}

impl MessageArgument {
    #[inline(always)]
    pub unsafe fn c_string(&self) -> Ptr<Ptr<i8>> { Ptr::new(&raw const self.ast_string as *mut Ptr<i8>) }

    #[inline(always)]
    pub unsafe fn js_string(&self) -> Ptr<Handle_2<String>> {
        Ptr::new(&raw const self.ast_string as *mut Handle_2<String>)
    }
}

impl MessageArgument {
    #[inline]
    pub unsafe fn new() -> Self { Self { ast_string: Ptr::null(), type_: MessageDetailsType::None } }

    #[inline]
    pub unsafe fn with_ast_raw_string(s: Ptr<AstRawString>) -> Self {
        Self {
            ast_string: s,
            type_: if s.is_null() { MessageDetailsType::None } else { MessageDetailsType::AstRawString },
        }
    }

    #[inline]
    pub unsafe fn with_c_str(s: Ptr<i8>) -> Self {
        let this = Self {
            ast_string: Ptr::null(),
            type_: if s.is_null() { MessageDetailsType::None } else { MessageDetailsType::ConstCharString },
        };
        *this.c_string().m() = s;
        this
    }
}

impl MessageDetails {
    pub const MAX_ARGUMENT_COUNT: i32 = 3;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            start_position: -1,
            end_position: -1,
            message: MessageTemplate::None,
            args: {
                let mut v = rt::room!([MessageArgument; 3]);
                rt::construct_array(v.p().cast::<MessageArgument>(), rt::len(v.p()), |e_2| {
                    *e_2.m() = MessageArgument::new()
                });
                v
            },
        }
    }

    #[inline]
    pub unsafe fn with_start_position(
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: Ptr<AstRawString>,
    ) -> Self {
        Self {
            start_position,
            end_position,
            message,
            args: [MessageArgument::with_ast_raw_string(arg0), MessageArgument::new(), MessageArgument::new()],
        }
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: Ptr<AstRawString>,
        arg1: Ptr<i8>,
    ) {
        self.m().start_position = start_position;
        self.m().end_position = end_position;
        self.m().message = message;
        self.m().args =
            [MessageArgument::with_ast_raw_string(arg0), MessageArgument::with_c_str(arg1), MessageArgument::new()];
        rt::dcheck!(!arg0.is_null());
        rt::dcheck!(!arg1.is_null());
    }

    #[inline]
    pub unsafe fn construct_ast_raw_string(
        &self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: Ptr<AstRawString>,
        arg1: Ptr<AstRawString>,
        arg2: Ptr<i8>,
    ) {
        self.m().start_position = start_position;
        self.m().end_position = end_position;
        self.m().message = message;
        self.m().args = [
            MessageArgument::with_ast_raw_string(arg0),
            MessageArgument::with_ast_raw_string(arg1),
            MessageArgument::with_c_str(arg2),
        ];
        rt::dcheck!(!arg0.is_null());
        rt::dcheck!(!arg1.is_null());
        rt::dcheck!(!arg2.is_null());
    }

    #[inline]
    pub unsafe fn with_start_position_str(
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: Ptr<i8>,
    ) -> Self {
        Self {
            start_position,
            end_position,
            message,
            args: [MessageArgument::with_c_str(arg0), MessageArgument::new(), MessageArgument::new()],
        }
    }

    #[inline]
    pub unsafe fn start_pos(&self) -> i32 { self.start_position }

    #[inline]
    pub unsafe fn message(&self) -> MessageTemplate { self.message }
}

impl PendingCompilationErrorHandler {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            has_pending_error: false,
            stack_overflow: false,
            unidentifiable_error: false,
            error_details: MessageDetails::new(),
            warning_messages: forward_list::new(),
        }
    }

    #[inline]
    pub unsafe fn stack_overflow(&self) -> bool { self.stack_overflow }

    #[inline]
    pub unsafe fn set_stack_overflow(&self) {
        self.m().has_pending_error = true;
        self.m().stack_overflow = true;
    }

    #[inline]
    pub unsafe fn has_pending_error(&self) -> bool { self.has_pending_error }

    #[inline]
    pub unsafe fn has_pending_warnings(&self) -> bool { !self.warning_messages.empty() }

    #[inline]
    pub unsafe fn set_unidentifiable_error(&self) {
        self.m().has_pending_error = true;
        self.m().unidentifiable_error = true;
    }

    #[inline]
    pub unsafe fn clear_unidentifiable_error(&self) {
        self.m().has_pending_error = false;
        self.m().unidentifiable_error = false;
    }

    #[inline]
    pub unsafe fn has_error_unidentifiable_by_preparser(&self) -> bool { self.unidentifiable_error }
}

impl rt::Destroy for PendingCompilationErrorHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PendingCompilationErrorHandler) { PendingCompilationErrorHandler::destroy(&*this) }
}

rt::forward!(PendingCompilationErrorHandler as New: new() -> Self = Self::new);

impl MessageDetails {
    pub unsafe fn set_string(&self, index: i32, string: Handle_2<String>, isolate: Ptr<Isolate>) {
        rt::dcheck!(!matches!(
            self.args.p().cast::<MessageArgument>().offset(index as isize).type_,
            MessageDetailsType::MainThreadHandle
        ));
        self.args.p().cast::<MessageArgument>().offset(index as isize).m().type_ = MessageDetailsType::MainThreadHandle;
        *self.args.p().cast::<MessageArgument>().offset(index as isize).js_string().m() = string;
    }
}

rt::forward!(MessageDetails as SetString<Isolate>: set_string(&self, index: i32, string: Handle_2<String>, isolate: Ptr<Isolate>) = Self::set_string);

impl MessageDetails {
    pub unsafe fn set_string_local_isolate(&self, index: i32, string: Handle_2<String>, isolate: Ptr<LocalIsolate>) {
        rt::dcheck!(!matches!(
            self.args.p().cast::<MessageArgument>().offset(index as isize).type_,
            MessageDetailsType::MainThreadHandle
        ));
        self.args.p().cast::<MessageArgument>().offset(index as isize).m().type_ = MessageDetailsType::MainThreadHandle;
        *self.args.p().cast::<MessageArgument>().offset(index as isize).js_string().m() =
            isolate.heap_mut().new_persistent_handle_object(string);
    }
}

rt::forward!(MessageDetails as SetString<LocalIsolate>: set_string(&self, index: i32, string: Handle_2<String>, isolate: Ptr<LocalIsolate>) = Self::set_string_local_isolate);

pub trait SetString<T>: Sized {
    unsafe fn set_string(&self, index: i32, string: Handle_2<String>, isolate: Ptr<T>);
}

impl MessageDetails {
    pub unsafe fn prepare<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>)
    where
        Self: SetString<IsolateT>,
    {
        for i in 0..Self::MAX_ARGUMENT_COUNT {
            match self.args.p().cast::<MessageArgument>().offset(i as isize).type_ {
                MessageDetailsType::AstRawString => {
                    <Self as SetString<IsolateT>>::set_string(
                        self,
                        i,
                        Handle_2::<String>::from_handle(
                            self.args.p().cast::<MessageArgument>().offset(i as isize).ast_string.string(),
                        ),
                        isolate,
                    );
                }
                MessageDetailsType::None | MessageDetailsType::ConstCharString => {
                    // We can delay allocation until arg_string(isolate).
                }
                MessageDetailsType::MainThreadHandle => {
                    // The message details might already be prepared, so skip them if this
                    // is the case.
                }
            }
        }
    }

    pub unsafe fn arg_string(&self, isolate: Ptr<Isolate>, index: i32) -> DirectHandle<String> {
        // `index` may be >= argc; in that case we return a default value to pass on
        // elsewhere.
        rt::dcheck!(index < Self::MAX_ARGUMENT_COUNT);
        match self.args.p().cast::<MessageArgument>().offset(index as isize).type_ {
            MessageDetailsType::MainThreadHandle => <DirectHandle<String>>::from_handle(
                *self.args.p().cast::<MessageArgument>().offset(index as isize).js_string(),
            ),
            MessageDetailsType::None => <DirectHandle<String>>::from_handle(Handle_2::<String>::null()),
            MessageDetailsType::ConstCharString => <DirectHandle<String>>::from_handle(
                isolate
                    .factory()
                    .new_string_from_utf8(
                        string_view::from_value(
                            *self.args.p().cast::<MessageArgument>().offset(index as isize).c_string(),
                        ),
                        AllocationType::Old,
                    )
                    .to_handle_checked(),
            ),
            MessageDetailsType::AstRawString => unreachable!(),
        }
    }

    pub unsafe fn get_location(&self, script: Handle_2<Script>) -> MessageLocation {
        rt::local!(v = MessageLocation::construct_with_script(script, self.start_position, self.end_position));
        *v
    }
}

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at(
        &self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: Ptr<i8>,
    ) {
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
        if self.has_pending_error && end_position >= self.error_details.start_pos() {
            return;
        }
        self.m().has_pending_error = true;
        self.m().error_details = MessageDetails::with_start_position_str(start_position, end_position, message, arg);
    }
}

rt::forward!(PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<i8>: report_message_at(&self, start_position: i32, end_position: i32, message: MessageTemplate, arg: Ptr<i8>) = Self::report_message_at);

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at_ast_raw_string(
        &self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: Ptr<AstRawString>,
    ) {
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
        if self.has_pending_error && end_position >= self.error_details.start_pos() {
            return;
        }
        self.m().has_pending_error = true;
        self.m().error_details = MessageDetails::with_start_position(start_position, end_position, message, arg);
    }
}

rt::forward!(PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<AstRawString>: report_message_at(&self, start_position: i32, end_position: i32, message: MessageTemplate, arg: Ptr<AstRawString>) = Self::report_message_at_ast_raw_string);

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at_ast_raw_string_with_arg1(
        &self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: Ptr<AstRawString>,
        arg1: Ptr<i8>,
    ) {
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
        if self.has_pending_error && end_position >= self.error_details.start_pos() {
            return;
        }
        self.m().has_pending_error = true;
        rt::local!(t = MessageDetails::construct(start_position, end_position, message, arg0, arg1));
        self.m().error_details = *t;
    }

    pub unsafe fn report_message_at_ast_raw_string_with_arg1_ast_raw_string(
        &self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: Ptr<AstRawString>,
        arg1: Ptr<AstRawString>,
        arg2: Ptr<i8>,
    ) {
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
        if self.has_pending_error && end_position >= self.error_details.start_pos() {
            return;
        }
        self.m().has_pending_error = true;
        rt::local!(
            t = MessageDetails::construct_ast_raw_string(start_position, end_position, message, arg0, arg1, arg2)
        );
        self.m().error_details = *t;
    }

    pub unsafe fn report_warning_at(
        &self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: Ptr<i8>,
    ) {
        self.warning_messages.emplace_front::<MessageDetails>(Ptr::to(&mut MessageDetails::with_start_position_str(
            start_position,
            end_position,
            message,
            arg,
        )));
    }

    /// Handle warnings detected during compilation.
    pub unsafe fn prepare_warnings<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>)
    where
        MessageDetails: SetString<IsolateT>,
    {
        // DCHECK(!has_pending_error());
        let begin = self.warning_messages.begin_mut();
        let end = self.warning_messages.end_mut();
        while ne(begin, end) {
            let warning = begin.deref();
            warning.prepare::<IsolateT>(isolate);
            begin.inc();
        }
    }

    /// Handle errors detected during parsing.
    pub unsafe fn prepare_errors<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>, ast_value_factory: Ptr<AstValueFactory>)
    where
        AstRawString: Internalize<IsolateT>,
        MessageDetails: SetString<IsolateT>,
    {
        if self.stack_overflow() {
            return;
        }
        // DCHECK(has_pending_error());
        // Internalize ast values for throwing the pending error.
        ast_value_factory.internalize(isolate);
        self.error_details.prepare::<IsolateT>(isolate);
    }

    pub unsafe fn report_warnings(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) {
        rt::dcheck!(!self.has_pending_error());
        let begin = self.warning_messages.begin();
        let end = self.warning_messages.end();
        while ne_message_details(begin, end) {
            let warning = begin.deref();
            let mut location = warning.get_location(script);
            let argument = warning.arg_string(isolate, 0);
            // DCHECK_LT(warning.ArgCount(), 2);  // Arg1 is only used for errors.
            let message = <DirectHandle<JSMessageObject>>::from_handle(MessageHandler::make_message_object(
                isolate,
                warning.message(),
                location.p(),
                DirectHandle::from_direct_handle(argument),
                DirectHandle::null(),
            ));
            message.set_error_level(v8_isolate::Isolate::MESSAGE_WARNING as i32);
            MessageHandler::report_message(isolate, location.p(), message);
            begin.inc();
        }
    }

    pub unsafe fn report_errors(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) {
        if self.stack_overflow() {
            isolate.stack_overflow();
        } else {
            rt::dcheck!(self.has_pending_error());
            self.throw_pending_error(isolate, script);
        }
    }

    pub unsafe fn throw_pending_error(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) {
        if !self.has_pending_error {
            return;
        }
        let mut location = self.error_details.get_location(script);
        let mut num_args: i32 = 0;
        let mut args = rt::room!([DirectHandle<Object, Handle<Object>>; MessageDetails::MAX_ARGUMENT_COUNT as usize]);
        rt::construct_array(args.p().cast::<DirectHandle<Object, Handle<Object>>>(), rt::len(args.p()), |e_1| {
            *e_1.m() = DirectHandle::<Object, Handle<Object>>::new()
        });
        while num_args < MessageDetails::MAX_ARGUMENT_COUNT {
            *args.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(num_args as isize).m() =
                DirectHandle::from_direct_handle(self.error_details.arg_string(isolate, num_args));
            if (*args.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(num_args as isize)).is_null() {
                break;
            }
            num_args += 1;
        }
        isolate.debug().on_compile_error(DirectHandle::from_handle(script));
        let factory = isolate.factory();
        let error = <DirectHandle<JSObject>>::from_handle(factory.new_syntax_error_with_args_object(
            self.error_details.message(),
            vector_of_with_size::<DirectHandle<Object, Handle<Object>>>(args.p().cast(), num_args as usize).to_vector(),
        ));
        isolate.throw_at(error, location.p());
    }

    pub unsafe fn format_error_message_for_test(&self, isolate: Ptr<Isolate>) -> DirectHandle<String> {
        self.error_details.prepare(isolate);
        let mut num_args: i32 = 0;
        let mut args = rt::room!([DirectHandle<Object, Handle<Object>>; MessageDetails::MAX_ARGUMENT_COUNT as usize]);
        rt::construct_array(args.p().cast::<DirectHandle<Object, Handle<Object>>>(), rt::len(args.p()), |e_1| {
            *e_1.m() = DirectHandle::<Object, Handle<Object>>::new()
        });
        while num_args < MessageDetails::MAX_ARGUMENT_COUNT {
            *args.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(num_args as isize).m() =
                DirectHandle::from_direct_handle(self.error_details.arg_string(isolate, num_args));
            if (*args.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(num_args as isize)).is_null() {
                break;
            }
            num_args += 1;
        }
        MessageFormatter::format(
            isolate,
            self.error_details.message(),
            vector_of_with_size::<DirectHandle<Object, Handle<Object>>>(args.p().cast(), num_args as usize).to_vector(),
        )
    }
}
