// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/pending-compilation-error-handler.cc, src/parsing/pending-compilation-error-handler.h

use std::ptr;
use crate::include::v8_isolate;
use crate::lib::forward_list::{
    __forward_list_const_iterator, __forward_list_iterator, forward_list, ne, ne_message_details,
};
use crate::lib::string_view::string_view;
use crate::src::ast::{ast, ast_value_factory, modules};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory, EmptyString};
use crate::src::base::logging::unreachable;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::common::globals::{AllocationType, PtrComprCageBase};
use crate::src::common::message_template::MessageTemplate;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{MessageFormatter, MessageHandler, MessageLocation};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory_base;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace, FactoryBase,
    IndirectHandle, ReadOnlyRoots, StringTable,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::intl_objects::IsEqualTo;
use crate::src::objects::js_objects::JSMessageObject;
use crate::src::objects::objects::Object;
use crate::src::objects::off_heap_hash_table::New;
use crate::src::objects::script::Script;
use crate::src::objects::string::{EqualityType, InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parser_base::ReportMessageAtWithStartPosition;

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
    pub unsafe fn destroy(this: *mut Self) { forward_list::destroy(&raw mut (*this).warning_messages); }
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
    pub unsafe fn new() -> Self { Self { ast_string: ptr::null(), type_: MessageDetailsType::None } }

    #[inline]
    pub unsafe fn with_ast_raw_string(s: *const AstRawString) -> Self {
        Self {
            ast_string: s,
            type_: if s.is_null() { MessageDetailsType::None } else { MessageDetailsType::AstRawString },
        }
    }

    #[inline]
    pub unsafe fn with_c_str(s: *const i8) -> Self {
        let mut this = Self {
            ast_string: ptr::null(),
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
            args: [MessageArgument::with_ast_raw_string(arg0), MessageArgument::new(), MessageArgument::new()],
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
        (*this).args =
            [MessageArgument::with_ast_raw_string(arg0), MessageArgument::with_c_str(arg1), MessageArgument::new()];
        rt::dcheck!(!arg0.is_null());
        rt::dcheck!(!arg1.is_null());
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
        (*this).args = [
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
        arg0: *const i8,
    ) -> Self {
        Self {
            start_position,
            end_position,
            message,
            args: [MessageArgument::with_c_str(arg0), MessageArgument::new(), MessageArgument::new()],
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
            warning_messages: forward_list::new(),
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
        !forward_list::empty(&raw const (*this).warning_messages)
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

impl MessageDetails {
    pub unsafe fn set_string(this: *mut Self, index: i32, string: Handle<String>, isolate: *mut Isolate) {
        rt::dcheck!(!matches!(
            (*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).type_,
            MessageDetailsType::MainThreadHandle
        ));
        (*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).type_ =
            MessageDetailsType::MainThreadHandle;
        *(*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).js_string() = string;
    }
}

rt::forward!(MessageDetails as SetString<Isolate>: set_string(this: *mut Self, index: i32, string: Handle<String>, isolate: *mut Isolate) = Self::set_string);

impl MessageDetails {
    pub unsafe fn set_string_local_isolate(
        this: *mut Self,
        index: i32,
        string: Handle<String>,
        isolate: *mut LocalIsolate,
    ) {
        rt::dcheck!(!matches!(
            (*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).type_,
            MessageDetailsType::MainThreadHandle
        ));
        (*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).type_ =
            MessageDetailsType::MainThreadHandle;
        *(*(&raw mut (*this).args as *mut MessageArgument).offset(index as isize)).js_string() =
            LocalHeap::new_persistent_handle_object::<String, _>(LocalIsolate::heap_mut(isolate), string);
    }
}

rt::forward!(MessageDetails as SetString<LocalIsolate>: set_string(this: *mut Self, index: i32, string: Handle<String>, isolate: *mut LocalIsolate) = Self::set_string_local_isolate);

pub trait SetString<T>: Sized {
    unsafe fn set_string(this: *mut MessageDetails, index: i32, string: Handle<String>, isolate: *mut T);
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
                        Handle::<String>::from_handle(AstRawString::string(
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
        rt::dcheck!(index < Self::MAX_ARGUMENT_COUNT);
        match (*(&raw const (*this).args as *const MessageArgument).offset(index as isize)).type_ {
            MessageDetailsType::MainThreadHandle => DirectHandle::from_handle(
                *(*(&raw const (*this).args as *const MessageArgument).offset(index as isize)).js_string(),
            ),
            MessageDetailsType::None => DirectHandle::from_handle(Handle::<String>::null()),
            MessageDetailsType::ConstCharString => DirectHandle::from_handle(
                Factory::new_string_from_utf8(
                    Isolate::factory(isolate),
                    string_view::from_value(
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

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const i8,
    ) {
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
        if (*this).has_pending_error && end_position >= MessageDetails::start_pos(&raw const (*this).error_details) {
            return;
        }
        (*this).has_pending_error = true;
        (*this).error_details = MessageDetails::with_start_position_str(start_position, end_position, message, arg);
    }
}

rt::forward!(PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<i8>: report_message_at(this: *mut Self, start_position: i32, end_position: i32, message: MessageTemplate, arg: *const i8) = Self::report_message_at);

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at_ast_raw_string(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const AstRawString,
    ) {
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
        if (*this).has_pending_error && end_position >= MessageDetails::start_pos(&raw const (*this).error_details) {
            return;
        }
        (*this).has_pending_error = true;
        (*this).error_details = MessageDetails::with_start_position(start_position, end_position, message, arg);
    }
}

rt::forward!(PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<AstRawString>: report_message_at(this: *mut Self, start_position: i32, end_position: i32, message: MessageTemplate, arg: *const AstRawString) = Self::report_message_at_ast_raw_string);

impl PendingCompilationErrorHandler {
    pub unsafe fn report_message_at_ast_raw_string_with_arg1(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const i8,
    ) {
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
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
        rt::dcheck!(
            (start_position == -1 && end_position == -1) || (start_position != -1 && start_position <= end_position)
        );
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
        forward_list::emplace_front::<MessageDetails, *mut MessageDetails>(
            &raw mut (*this).warning_messages,
            &mut MessageDetails::with_start_position_str(start_position, end_position, message, arg),
        );
    }

    /// Handle warnings detected during compilation.
    pub unsafe fn prepare_warnings<IsolateT: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        MessageDetails: SetString<IsolateT>,
    {
        // DCHECK(!has_pending_error());
        let mut begin = forward_list::begin_mut(&raw mut (*this).warning_messages);
        let end = forward_list::end_mut(&raw mut (*this).warning_messages);
        while ne(begin, end) {
            let warning = __forward_list_iterator::deref(&raw const begin);
            MessageDetails::prepare::<IsolateT>(warning, isolate);
            __forward_list_iterator::inc(&raw mut begin);
        }
    }

    /// Handle errors detected during parsing.
    pub unsafe fn prepare_errors<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        ast_value_factory: *mut AstValueFactory,
    ) where
        FactoryBase<T>: EmptyString + ReadOnlyRoots + AllocateRawWithImmortalMap + factory_base::Isolate<IsolateT>,
        IsolateT: ast_value_factory::Factory<T> + StringTable,
        DirectHandle<InternalizedString>: IndirectHandle<IsolateT, InternalizedString>,
        PtrComprCageBase: New<IsolateT>,
        String: IsEqualTo<u8, IsolateT, { EqualityType::NoLengthCheck as i32 }>
            + IsEqualTo<u16, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
        Tagged<SeqTwoByteString>: modules::Handle<IsolateT, SeqTwoByteString>,
        MessageDetails: SetString<IsolateT>,
    {
        if Self::stack_overflow(this) {
            return;
        }
        // DCHECK(has_pending_error());
        // Internalize ast values for throwing the pending error.
        AstValueFactory::internalize::<IsolateT, T>(ast_value_factory, isolate);
        MessageDetails::prepare::<IsolateT>(&raw mut (*this).error_details, isolate);
    }

    pub unsafe fn report_warnings(this: *const Self, isolate: *mut Isolate, script: Handle<Script>) {
        rt::dcheck!(!Self::has_pending_error(this));
        let mut begin = <forward_list<MessageDetails>>::begin(&raw const (*this).warning_messages);
        let end = <forward_list<MessageDetails>>::end(&raw const (*this).warning_messages);
        while ne_message_details(begin, end) {
            let warning = __forward_list_const_iterator::deref(&raw const begin);
            let location = MessageDetails::get_location(warning, script);
            let argument = MessageDetails::arg_string(warning, isolate, 0);
            // DCHECK_LT(warning.ArgCount(), 2);  // Arg1 is only used for errors.
            let message = DirectHandle::from_handle(MessageHandler::make_message_object(
                isolate,
                MessageDetails::message(warning),
                &raw const location,
                DirectHandle::from_direct_handle(argument),
                DirectHandle::null(),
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
            rt::dcheck!(Self::has_pending_error(this));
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
            *(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize) = DirectHandle::from_direct_handle(
                MessageDetails::arg_string(&raw const (*this).error_details, isolate, num_args),
            );
            if (*(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize)).is_null() {
                break;
            }
            num_args += 1;
        }
        Debug::on_compile_error(Isolate::debug(isolate), DirectHandle::from_handle(script));
        let factory = Isolate::factory(isolate);
        let error = DirectHandle::from_handle(Factory::new_syntax_error_with_args_object(
            factory,
            MessageDetails::message(&raw const (*this).error_details),
            vector_of_with_size::<_, Vector<DirectHandle<Object>>>(
                &raw mut args as *mut DirectHandle<Object>,
                num_args as usize,
            )
            .to_vector(),
        ));
        Isolate::throw_at(isolate, error, &raw mut location);
    }

    pub unsafe fn format_error_message_for_test(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<String> {
        MessageDetails::prepare(&raw mut (*this).error_details, isolate);
        let mut num_args: i32 = 0;
        let mut args = rt::room!([DirectHandle<Object>; MessageDetails::MAX_ARGUMENT_COUNT as usize]);
        rt::construct_array(&raw mut args as *mut DirectHandle<Object>, rt::len(&raw const args), |e_1| {
            *e_1 = DirectHandle::<Object>::new()
        });
        while num_args < MessageDetails::MAX_ARGUMENT_COUNT {
            *(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize) = DirectHandle::from_direct_handle(
                MessageDetails::arg_string(&raw const (*this).error_details, isolate, num_args),
            );
            if (*(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize)).is_null() {
                break;
            }
            num_args += 1;
        }
        MessageFormatter::format(
            isolate,
            MessageDetails::message(&raw const (*this).error_details),
            vector_of_with_size::<_, Vector<DirectHandle<Object>>>(
                &raw mut args as *mut DirectHandle<Object>,
                num_args as usize,
            )
            .to_vector(),
        )
    }
}
