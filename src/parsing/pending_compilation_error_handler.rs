// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/pending-compilation-error-handler.cc, src/parsing/pending-compilation-error-handler.h

use crate::include::v8_isolate;
use crate::lib::forward_list::{
    __forward_list_const_iterator, __forward_list_iterator, __forward_list_node, forward_list, ne, ne_message_details,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::base::logging::unreachable;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::common::globals::{AllocationType, PtrComprCageBase};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::New;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{Isolate, StringTable};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{MessageFormatter, MessageHandler, MessageLocation};
use crate::src::handles::handles::{DirectHandle, DirectHandle_2, Handle, Handle_2, IndirectHandle};
use crate::src::heap::factory_base;
use crate::src::heap::factory::{AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace, Factory};
use crate::src::heap::factory_base::{AllocateRawWithImmortalMap, EmptyString, FactoryBase, ReadOnlyRoots};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::debug_objects::StackTraceInfo;
use crate::src::objects::js_objects::{JSMessageObject, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::string::{EqualityType, InternalizedString, IsEqualTo, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::Tagged;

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
    pub unsafe fn destroy(this: *mut Self) {
        <forward_list<MessageDetails>>::destroy(&raw mut (*this).warning_messages);
    }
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
    pub ast_string: *const AstRawString,
    pub type_: MessageDetailsType,
}

impl MessageArgument {
    #[inline(always)]
    pub unsafe fn c_string(&self) -> *mut *const i8 { &raw const self.ast_string as *mut *const i8 }

    #[inline(always)]
    pub unsafe fn js_string(&self) -> *mut Handle<String> { &raw const self.ast_string as *mut Handle<String> }
}

impl MessageArgument {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { ast_string: std::ptr::null::<AstRawString>(), type_: MessageDetailsType::None }
    }

    #[inline]
    pub unsafe fn with_s(s: *const AstRawString) -> Self {
        Self {
            ast_string: s,
            type_: if s.is_null() { MessageDetailsType::None } else { MessageDetailsType::AstRawString },
        }
    }

    #[inline]
    pub unsafe fn with_s_str(s: *const i8) -> Self {
        let mut this = Self {
            ast_string: std::ptr::null::<AstRawString>(),
            type_: if s.is_null() { MessageDetailsType::None } else { MessageDetailsType::ConstCharString },
        };
        *this.c_string() = s;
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
                rt::construct_array(&raw mut v as *mut MessageArgument, rt::len(&raw const v), |e_2| {
                    *e_2 = MessageArgument::new()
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
        arg0: *const AstRawString,
    ) -> Self {
        Self {
            start_position,
            end_position,
            message,
            args: [MessageArgument::with_s(arg0), MessageArgument::new(), MessageArgument::new()],
        }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const i8,
    ) {
        (*this).start_position = start_position;
        (*this).end_position = end_position;
        (*this).message = message;
        (*this).args = [MessageArgument::with_s(arg0), MessageArgument::with_s_str(arg1), MessageArgument::new()];
    }

    #[inline]
    pub unsafe fn construct_ast_raw_string(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const AstRawString,
        arg2: *const i8,
    ) {
        (*this).start_position = start_position;
        (*this).end_position = end_position;
        (*this).message = message;
        (*this).args =
            [MessageArgument::with_s(arg0), MessageArgument::with_s(arg1), MessageArgument::with_s_str(arg2)];
    }

    #[inline]
    pub unsafe fn with_start_position_str(
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const i8,
    ) -> Self {
        Self {
            start_position,
            end_position,
            message,
            args: [MessageArgument::with_s_str(arg0), MessageArgument::new(), MessageArgument::new()],
        }
    }

    #[inline]
    pub unsafe fn start_pos(this: *const Self) -> i32 { (*this).start_position }

    #[inline]
    pub unsafe fn message(this: *const Self) -> MessageTemplate { (*this).message }
}

impl PendingCompilationErrorHandler {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            has_pending_error: false,
            stack_overflow: false,
            unidentifiable_error: false,
            error_details: MessageDetails::new(),
            warning_messages: <forward_list<MessageDetails>>::new(),
        }
    }

    #[inline]
    pub unsafe fn stack_overflow(this: *const Self) -> bool { (*this).stack_overflow }

    #[inline]
    pub unsafe fn set_stack_overflow(this: *mut Self) {
        (*this).has_pending_error = true;
        (*this).stack_overflow = true;
    }

    #[inline]
    pub unsafe fn has_pending_error(this: *const Self) -> bool { (*this).has_pending_error }

    #[inline]
    pub unsafe fn has_pending_warnings(this: *const Self) -> bool {
        !<forward_list<MessageDetails>>::empty(&raw const (*this).warning_messages)
    }

    #[inline]
    pub unsafe fn set_unidentifiable_error(this: *mut Self) {
        (*this).has_pending_error = true;
        (*this).unidentifiable_error = true;
    }

    #[inline]
    pub unsafe fn clear_unidentifiable_error(this: *mut Self) {
        (*this).has_pending_error = false;
        (*this).unidentifiable_error = false;
    }

    #[inline]
    pub unsafe fn has_error_unidentifiable_by_preparser(this: *const Self) -> bool { (*this).unidentifiable_error }
}

impl rt::Destroy for PendingCompilationErrorHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PendingCompilationErrorHandler) { PendingCompilationErrorHandler::destroy(this) }
}

pub trait SetString<T>: Sized {
    unsafe fn set_string(this: *mut MessageDetails, index: i32, string: Handle<String>, isolate: *mut T);
}

impl MessageDetails {
    pub unsafe fn set_string(this: *mut Self, index: i32, string: Handle<String>, isolate: *mut Isolate) {
        (*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).type_ =
            MessageDetailsType::MainThreadHandle;
        *(*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).js_string() = string;
    }
}

impl SetString<Isolate> for MessageDetails {
    #[inline(always)]
    unsafe fn set_string(this: *mut Self, index: i32, string: Handle<String>, isolate: *mut Isolate) {
        MessageDetails::set_string(this, index, string, isolate)
    }
}

impl MessageDetails {
    pub unsafe fn set_string_local_isolate(
        this: *mut Self,
        index: i32,
        string: Handle<String>,
        isolate: *mut LocalIsolate,
    ) {
        (*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).type_ =
            MessageDetailsType::MainThreadHandle;
        *(*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).js_string() =
            LocalHeap::new_persistent_handle_object::<String>(LocalIsolate::heap(isolate), string);
    }
}

impl SetString<LocalIsolate> for MessageDetails {
    #[inline(always)]
    unsafe fn set_string(this: *mut Self, index: i32, string: Handle<String>, isolate: *mut LocalIsolate) {
        MessageDetails::set_string_local_isolate(this, index, string, isolate)
    }
}

impl MessageDetails {
    pub unsafe fn prepare<IsolateT: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        Self: SetString<IsolateT>,
    {
        for i in 0..Self::MAX_ARGUMENT_COUNT {
            match (*(&raw mut (*this).args as *mut MessageArgument).offset(i as isize)).type_ {
                MessageDetailsType::AstRawString => {
                    <Self as SetString<IsolateT>>::set_string(
                        this,
                        i,
                        Handle::<String>::from_handle::<InternalizedString>(AstRawString::string(
                            (*(&raw mut (*this).args as *mut MessageArgument).offset(i as isize)).ast_string,
                        )),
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

    pub unsafe fn arg_string(this: *const Self, isolate: *mut Isolate, index: i32) -> DirectHandle<String> {
        // `index` may be >= argc; in that case we return a default value to pass on
        // elsewhere.
        match (*(&raw const (*this).args as *const MessageArgument).offset(index as isize)).type_ {
            MessageDetailsType::MainThreadHandle => DirectHandle::<String>::from_handle(
                *(*(&raw const (*this).args as *const MessageArgument).offset(index as isize)).js_string(),
            ),
            MessageDetailsType::None => DirectHandle::<String>::from_handle(Handle::<String>::null()),
            MessageDetailsType::ConstCharString => DirectHandle::<String>::from_handle(
                Factory::new_string_from_utf8(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, CharTraitsI8>::from_s(
                        *(*(&raw const (*this).args as *const MessageArgument).offset(index as isize)).c_string(),
                    ),
                    AllocationType::Old,
                )
                .to_handle_checked(),
            ),
            MessageDetailsType::AstRawString => unreachable!(),
        }
    }

    pub unsafe fn get_location(this: *const Self, script: Handle<Script>) -> MessageLocation {
        rt::local!(v = MessageLocation::construct_with_script(script, (*this).start_position, (*this).end_position));
        *v
    }
}

pub trait ReportMessageAt<T>: Sized {
    unsafe fn report_message_at(
        this: *mut PendingCompilationErrorHandler,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const T,
    );
}

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const i8,
    ) {
        if (*this).has_pending_error && end_position >= MessageDetails::start_pos(&raw const (*this).error_details) {
            return;
        }
        (*this).has_pending_error = true;
        (*this).error_details = MessageDetails::with_start_position_str(start_position, end_position, message, arg);
    }
}

impl ReportMessageAt<i8> for PendingCompilationErrorHandler {
    #[inline(always)]
    unsafe fn report_message_at(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const i8,
    ) {
        PendingCompilationErrorHandler::report_message_at(this, start_position, end_position, message, arg)
    }
}

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at_ast_raw_string(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const AstRawString,
    ) {
        if (*this).has_pending_error && end_position >= MessageDetails::start_pos(&raw const (*this).error_details) {
            return;
        }
        (*this).has_pending_error = true;
        (*this).error_details = MessageDetails::with_start_position(start_position, end_position, message, arg);
    }
}

impl ReportMessageAt<AstRawString> for PendingCompilationErrorHandler {
    #[inline(always)]
    unsafe fn report_message_at(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const AstRawString,
    ) {
        PendingCompilationErrorHandler::report_message_at_ast_raw_string(
            this,
            start_position,
            end_position,
            message,
            arg,
        )
    }
}

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at_ast_raw_string_with_arg1(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const i8,
    ) {
        if (*this).has_pending_error && end_position >= MessageDetails::start_pos(&raw const (*this).error_details) {
            return;
        }
        (*this).has_pending_error = true;
        {
            rt::local!(t = MessageDetails::construct(start_position, end_position, message, arg0, arg1));
            (*this).error_details = *t;
        }
    }

    pub unsafe fn report_message_at_ast_raw_string_with_arg1_ast_raw_string(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const AstRawString,
        arg2: *const i8,
    ) {
        if (*this).has_pending_error && end_position >= MessageDetails::start_pos(&raw const (*this).error_details) {
            return;
        }
        (*this).has_pending_error = true;
        {
            rt::local!(
                t = MessageDetails::construct_ast_raw_string(start_position, end_position, message, arg0, arg1, arg2)
            );
            (*this).error_details = *t;
        }
    }

    pub unsafe fn report_warning_at(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const i8,
    ) {
        <forward_list<MessageDetails>>::emplace_front::<*mut MessageDetails, MessageDetails>(
            &raw mut (*this).warning_messages,
            &mut MessageDetails::with_start_position_str(start_position, end_position, message, arg),
        );
    }

    /// Handle warnings detected during compilation.
    pub unsafe fn prepare_warnings<IsolateT: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        MessageDetails: SetString<IsolateT>,
    {
        let mut begin = <forward_list<MessageDetails>>::begin(&raw mut (*this).warning_messages);
        let end = <forward_list<MessageDetails>>::end(&raw mut (*this).warning_messages);
        while ne::<MessageDetails>(begin, end) {
            let warning = __forward_list_iterator::<*mut __forward_list_node<MessageDetails>>::deref(&raw const begin);
            MessageDetails::prepare::<IsolateT>(warning, isolate);
            __forward_list_iterator::<*mut __forward_list_node<MessageDetails>>::inc(&raw mut begin);
        }
    }

    /// Handle errors detected during parsing.
    pub unsafe fn prepare_errors<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        ast_value_factory: *mut AstValueFactory,
    ) where
        FactoryBase<T>: EmptyString + ReadOnlyRoots + AllocateRawWithImmortalMap + factory_base::Isolate<IsolateT>,
        IsolateT: isolate::Factory<T> + StringTable,
        DirectHandle<InternalizedString>: IndirectHandle<IsolateT, InternalizedString>,
        PtrComprCageBase: New<IsolateT>,
        String: IsEqualTo<u8, IsolateT, { EqualityType::NoLengthCheck as i32 }>
            + IsEqualTo<u16, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: DirectHandle_2<IsolateT, InternalizedString>,
        T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: Handle_2<IsolateT, SeqOneByteString>,
        Tagged<SeqTwoByteString>: Handle_2<IsolateT, SeqTwoByteString>,
        MessageDetails: SetString<IsolateT>,
    {
        if Self::stack_overflow(this) {
            return;
        }
        // Internalize ast values for throwing the pending error.
        AstValueFactory::internalize::<IsolateT, T>(ast_value_factory, isolate);
        MessageDetails::prepare::<IsolateT>(&raw mut (*this).error_details, isolate);
    }

    pub unsafe fn report_warnings(this: *const Self, isolate: *mut Isolate, script: Handle<Script>) {
        let mut begin = <forward_list<MessageDetails>>::begin_const(&raw const (*this).warning_messages);
        let end = <forward_list<MessageDetails>>::end_const(&raw const (*this).warning_messages);
        while ne_message_details(begin, end) {
            let warning = __forward_list_const_iterator::deref(&raw const begin);
            let location = MessageDetails::get_location(warning, script);
            let argument = MessageDetails::arg_string(warning, isolate, 0);
            let message = DirectHandle::<JSMessageObject>::from_handle(MessageHandler::make_message_object(
                isolate,
                MessageDetails::message(warning),
                &raw const location,
                DirectHandle::<Object>::from_direct_handle(argument),
                DirectHandle::<StackTraceInfo>::null(),
            ));
            JSMessageObject::set_error_level(
                message.arrow().arrow().arrow(),
                v8_isolate::Isolate::MESSAGE_WARNING as i32,
            );
            MessageHandler::report_message(isolate, &raw const location, message);
            __forward_list_const_iterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn report_errors(this: *const Self, isolate: *mut Isolate, script: Handle<Script>) {
        if Self::stack_overflow(this) {
            Isolate::stack_overflow(isolate);
        } else {
            Self::throw_pending_error(this, isolate, script);
        }
    }

    pub unsafe fn throw_pending_error(this: *const Self, isolate: *mut Isolate, script: Handle<Script>) {
        if !(*this).has_pending_error {
            return;
        }
        let mut location = MessageDetails::get_location(&raw const (*this).error_details, script);
        let mut num_args: i32 = 0;
        let mut args = rt::room!([DirectHandle<Object>; MessageDetails::MAX_ARGUMENT_COUNT as usize]);
        rt::construct_array(&raw mut args as *mut DirectHandle<Object>, rt::len(&raw const args), |e_1| {
            *e_1 = DirectHandle::<Object>::new()
        });
        while num_args < MessageDetails::MAX_ARGUMENT_COUNT {
            *(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize) =
                DirectHandle::<Object>::from_direct_handle(MessageDetails::arg_string(
                    &raw const (*this).error_details,
                    isolate,
                    num_args,
                ));
            if (*(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize)).is_null() {
                break;
            }
            num_args += 1;
        }
        Debug::on_compile_error(Isolate::debug(isolate), DirectHandle::<Script>::from_handle(script));
        let factory = Isolate::factory(isolate);
        let error = DirectHandle::<JSObject>::from_handle(Factory::new_syntax_error_with_args_object(
            factory,
            MessageDetails::message(&raw const (*this).error_details),
            vector_of_with_size::<*mut DirectHandle<Object>, Vector<DirectHandle<Object>>>(
                &raw mut args as *mut DirectHandle<Object>,
                num_args as usize,
            )
            .to_object_direct_handle_vector(),
        ));
        Isolate::throw_at(isolate, error, &raw mut location);
    }

    pub unsafe fn format_error_message_for_test(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<String> {
        MessageDetails::prepare::<Isolate>(&raw mut (*this).error_details, isolate);
        let mut num_args: i32 = 0;
        let mut args = rt::room!([DirectHandle<Object>; MessageDetails::MAX_ARGUMENT_COUNT as usize]);
        rt::construct_array(&raw mut args as *mut DirectHandle<Object>, rt::len(&raw const args), |e_1| {
            *e_1 = DirectHandle::<Object>::new()
        });
        while num_args < MessageDetails::MAX_ARGUMENT_COUNT {
            *(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize) =
                DirectHandle::<Object>::from_direct_handle(MessageDetails::arg_string(
                    &raw const (*this).error_details,
                    isolate,
                    num_args,
                ));
            if (*(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize)).is_null() {
                break;
            }
            num_args += 1;
        }
        MessageFormatter::format(
            isolate,
            MessageDetails::message(&raw const (*this).error_details),
            vector_of_with_size::<*mut DirectHandle<Object>, Vector<DirectHandle<Object>>>(
                &raw mut args as *mut DirectHandle<Object>,
                num_args as usize,
            )
            .to_object_direct_handle_vector(),
        )
    }
}
