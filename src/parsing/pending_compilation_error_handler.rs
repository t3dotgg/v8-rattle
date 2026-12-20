// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/pending-compilation-error-handler.cc, src/parsing/pending-compilation-error-handler.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::forward_list::{
    __forward_list_const_iterator_be2f, __forward_list_iterator, __forward_list_node, forward_list, op_ne,
    op_ne___forward_list_const_iterator_be2f_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_T_usize_249_a1b3f;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{MessageFormatter, MessageHandler, MessageLocation};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::debug_objects::StackTraceInfo;
use crate::src::objects::js_objects::{JSMessageObject, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::string::{InternalizedString, String_};

impl PendingCompilationErrorHandler_MessageDetails {
    pub unsafe fn SetString(this: *mut Self, index: i32, string: Handle<String_>, isolate: *mut Isolate) {
        (*(&raw mut (*this).args_ as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
            .offset(index as isize))
        .type_ = Self::kMainThreadHandle;
        *(*(&raw mut (*this).args_ as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
            .offset(index as isize))
        .js_string() = string;
    }

    pub unsafe fn SetString_LocalIsolate_ptr(
        this: *mut Self,
        index: i32,
        string: Handle<String_>,
        isolate: *mut LocalIsolate,
    ) {
        (*(&raw mut (*this).args_ as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
            .offset(index as isize))
        .type_ = Self::kMainThreadHandle;
        *(*(&raw mut (*this).args_ as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
            .offset(index as isize))
        .js_string() =
            LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<String_>(LocalIsolate::heap(isolate), string);
    }

    pub unsafe fn Prepare_Isolate(this: *mut Self, isolate: *mut Isolate) {
        for i in 0..Self::kMaxArgumentCount {
            match (*(&raw mut (*this).args_ as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
                .offset(i as isize))
            .type_
            {
                Self::kAstRawString => {
                    Self::SetString(
                        this,
                        i,
                        Handle::<String_>::new_T_172::<InternalizedString>(AstRawString::string(
                            (*(&raw mut (*this).args_
                                as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
                                .offset(i as isize))
                            .ast_string,
                        )),
                        isolate,
                    );
                }
                Self::kNone | Self::kConstCharString => {
                    // We can delay allocation until ArgString(isolate).
                }
                Self::kMainThreadHandle => {
                    // The message details might already be prepared, so skip them if this
                    // is the case.
                }
                _ => {}
            }
        }
    }

    pub unsafe fn Prepare_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        for i in 0..Self::kMaxArgumentCount {
            match (*(&raw mut (*this).args_ as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
                .offset(i as isize))
            .type_
            {
                Self::kAstRawString => {
                    Self::SetString_LocalIsolate_ptr(
                        this,
                        i,
                        Handle::<String_>::new_T_172::<InternalizedString>(AstRawString::string(
                            (*(&raw mut (*this).args_
                                as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument)
                                .offset(i as isize))
                            .ast_string,
                        )),
                        isolate,
                    );
                }
                Self::kNone | Self::kConstCharString => {
                    // We can delay allocation until ArgString(isolate).
                }
                Self::kMainThreadHandle => {
                    // The message details might already be prepared, so skip them if this
                    // is the case.
                }
                _ => {}
            }
        }
    }

    pub unsafe fn ArgString(this: *const Self, isolate: *mut Isolate, index: i32) -> DirectHandle<String_> {
        // `index` may be >= argc; in that case we return a default value to pass on
        // elsewhere.
        match (*(&raw const (*this).args_ as *const PendingCompilationErrorHandler_MessageDetails_MessageArgument)
            .offset(index as isize))
        .type_
        {
            Self::kMainThreadHandle => {
                return DirectHandle::<String_>::internal_new_T_674_f08ef(
                    *(*(&raw const (*this).args_
                        as *const PendingCompilationErrorHandler_MessageDetails_MessageArgument)
                        .offset(index as isize))
                    .js_string(),
                );
            }
            Self::kNone => return DirectHandle::<String_>::internal_new_T_674_f08ef(Handle::<String_>::null()),
            Self::kConstCharString => {
                return DirectHandle::<String_>::internal_new_T_674_f08ef(
                    Factory::NewStringFromUtf8(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                            *(*(&raw const (*this).args_
                                as *const PendingCompilationErrorHandler_MessageDetails_MessageArgument)
                                .offset(index as isize))
                            .c_string(),
                        ),
                        allocation_type::kOld,
                    )
                    .ToHandleChecked(),
                );
            }
            Self::kAstRawString => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetLocation(this: *const Self, script: Handle<Script>) -> MessageLocation {
        rt::local!(v_1, MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(v_1, script, (*this).start_position_, (*this).end_position_);
        *v_1
    }
}

impl PendingCompilationErrorHandler {
    pub unsafe fn ReportMessageAt(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const i8,
    ) {
        if (*this).has_pending_error_
            && end_position
                >= PendingCompilationErrorHandler_MessageDetails::start_pos(&raw const (*this).error_details_)
        {
            return;
        }
        (*this).has_pending_error_ = true;
        (*this).error_details_ = PendingCompilationErrorHandler_MessageDetails::new_i32_i32_MessageTemplate_i8_ptr(
            start_position,
            end_position,
            message,
            arg,
        );
    }

    pub unsafe fn ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const AstRawString,
    ) {
        if (*this).has_pending_error_
            && end_position
                >= PendingCompilationErrorHandler_MessageDetails::start_pos(&raw const (*this).error_details_)
        {
            return;
        }
        (*this).has_pending_error_ = true;
        (*this).error_details_ =
            PendingCompilationErrorHandler_MessageDetails::new_i32_i32_MessageTemplate_AstRawString_ptr(
                start_position,
                end_position,
                message,
                arg,
            );
    }

    pub unsafe fn ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr_i8_ptr(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const i8,
    ) {
        if (*this).has_pending_error_
            && end_position
                >= PendingCompilationErrorHandler_MessageDetails::start_pos(&raw const (*this).error_details_)
        {
            return;
        }
        (*this).has_pending_error_ = true;
        {
            rt::local!(t_1, PendingCompilationErrorHandler_MessageDetails);
            PendingCompilationErrorHandler_MessageDetails::ctor(t_1, start_position, end_position, message, arg0, arg1);
            (*this).error_details_ = *t_1;
        }
    }

    pub unsafe fn ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr_AstRaw(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const AstRawString,
        arg2: *const i8,
    ) {
        if (*this).has_pending_error_
            && end_position
                >= PendingCompilationErrorHandler_MessageDetails::start_pos(&raw const (*this).error_details_)
        {
            return;
        }
        (*this).has_pending_error_ = true;
        {
            rt::local!(t_1, PendingCompilationErrorHandler_MessageDetails);
            PendingCompilationErrorHandler_MessageDetails::ctor_AstRawString_ptr(
                t_1,
                start_position,
                end_position,
                message,
                arg0,
                arg1,
                arg2,
            );
            (*this).error_details_ = *t_1;
        }
    }

    pub unsafe fn ReportWarningAt(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const i8,
    ) {
        <forward_list<PendingCompilationErrorHandler_MessageDetails>>::emplace_front_MessageDetails(
            &raw mut (*this).warning_messages_,
            &mut PendingCompilationErrorHandler_MessageDetails::new_i32_i32_MessageTemplate_i8_ptr(
                start_position,
                end_position,
                message,
                arg,
            ),
        );
    }

    /// Handle warnings detected during compilation.
    pub unsafe fn PrepareWarnings_Isolate(this: *mut Self, isolate: *mut Isolate) {
        let mut begin_1 = <forward_list<PendingCompilationErrorHandler_MessageDetails>>::__Cr_begin_88b69(
            &raw mut (*this).warning_messages_,
        );
        let end_1 =
            <forward_list<PendingCompilationErrorHandler_MessageDetails>>::end(&raw mut (*this).warning_messages_);
        while op_ne::<PendingCompilationErrorHandler_MessageDetails>(begin_1, end_1) {
            let warning = __forward_list_iterator::<
                *mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
            >::op_deref(&raw const begin_1);
            PendingCompilationErrorHandler_MessageDetails::Prepare_Isolate(warning, isolate);
            __forward_list_iterator::<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>::op_inc(
                &raw mut begin_1,
            );
        }
    }

    pub unsafe fn PrepareWarnings_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        let mut begin_1 = <forward_list<PendingCompilationErrorHandler_MessageDetails>>::__Cr_begin_88b69(
            &raw mut (*this).warning_messages_,
        );
        let end_1 =
            <forward_list<PendingCompilationErrorHandler_MessageDetails>>::end(&raw mut (*this).warning_messages_);
        while op_ne::<PendingCompilationErrorHandler_MessageDetails>(begin_1, end_1) {
            let warning = __forward_list_iterator::<
                *mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>,
            >::op_deref(&raw const begin_1);
            PendingCompilationErrorHandler_MessageDetails::Prepare_LocalIsolate(warning, isolate);
            __forward_list_iterator::<*mut __forward_list_node<PendingCompilationErrorHandler_MessageDetails>>::op_inc(
                &raw mut begin_1,
            );
        }
    }

    pub unsafe fn ReportWarnings(this: *const Self, isolate: *mut Isolate, script: Handle<Script>) {
        let mut begin_1 = <forward_list<PendingCompilationErrorHandler_MessageDetails>>::begin_const(
            &raw const (*this).warning_messages_,
        );
        let end_1 = <forward_list<PendingCompilationErrorHandler_MessageDetails>>::end_const(
            &raw const (*this).warning_messages_,
        );
        while op_ne___forward_list_const_iterator_be2f_ref(begin_1, end_1) {
            let warning = __forward_list_const_iterator_be2f::op_deref(&raw const begin_1);
            let location = PendingCompilationErrorHandler_MessageDetails::GetLocation(warning, script);
            let argument = PendingCompilationErrorHandler_MessageDetails::ArgString(warning, isolate, 0);
            let message = DirectHandle::<JSMessageObject>::internal_new_T_674_f08ef(MessageHandler::MakeMessageObject(
                isolate,
                PendingCompilationErrorHandler_MessageDetails::message(warning),
                &raw const location,
                DirectHandle::<Object>::new_T_669::<String_>(argument),
                DirectHandle::<StackTraceInfo>::null(),
            ));
            JSMessageObject::set_error_level(
                message.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                crate::include::v8_isolate::Isolate::kMessageWarning as i32,
            );
            MessageHandler::ReportMessage(isolate, &raw const location, message);
            __forward_list_const_iterator_be2f::op_inc(&raw mut begin_1);
        }
    }

    /// Handle errors detected during parsing.
    pub unsafe fn PrepareErrors_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        ast_value_factory: *mut AstValueFactory,
    ) {
        if Self::stack_overflow(this) {
            return;
        }
        // Internalize ast values for throwing the pending error.
        AstValueFactory::Internalize_Isolate(ast_value_factory, isolate);
        PendingCompilationErrorHandler_MessageDetails::Prepare_Isolate(&raw mut (*this).error_details_, isolate);
    }

    pub unsafe fn PrepareErrors_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        ast_value_factory: *mut AstValueFactory,
    ) {
        if Self::stack_overflow(this) {
            return;
        }
        // Internalize ast values for throwing the pending error.
        AstValueFactory::Internalize_LocalIsolate(ast_value_factory, isolate);
        PendingCompilationErrorHandler_MessageDetails::Prepare_LocalIsolate(&raw mut (*this).error_details_, isolate);
    }

    pub unsafe fn ReportErrors(this: *const Self, isolate: *mut Isolate, script: Handle<Script>) {
        if Self::stack_overflow(this) {
            Isolate::StackOverflow(isolate);
        } else {
            Self::ThrowPendingError(this, isolate, script);
        }
    }

    pub unsafe fn ThrowPendingError(this: *const Self, isolate: *mut Isolate, script: Handle<Script>) {
        if !(*this).has_pending_error_ {
            return;
        }
        let mut location =
            PendingCompilationErrorHandler_MessageDetails::GetLocation(&raw const (*this).error_details_, script);
        let mut num_args: i32 = 0;
        let mut args = rt::room!(
            [DirectHandle<Object>; PendingCompilationErrorHandler_MessageDetails::kMaxArgumentCount as usize]
        );
        rt::construct_array(&raw mut args as *mut DirectHandle<Object>, rt::len(&raw const args), |e_1| {
            *e_1 = DirectHandle::<Object>::new()
        });
        while num_args < PendingCompilationErrorHandler_MessageDetails::kMaxArgumentCount {
            *(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize) =
                DirectHandle::<Object>::new_T_669::<String_>(PendingCompilationErrorHandler_MessageDetails::ArgString(
                    &raw const (*this).error_details_,
                    isolate,
                    num_args,
                ));
            if (*(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize)).is_null() {
                break;
            }
            num_args = num_args.wrapping_add(1);
        }
        Debug::OnCompileError(Isolate::debug(isolate), DirectHandle::<Script>::internal_new_T_674_f08ef(script));
        let factory = Isolate::factory(isolate);
        let error = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Factory::NewSyntaxError_Vector_const_DirectHandle_Object(
                factory,
                PendingCompilationErrorHandler_MessageDetails::message(&raw const (*this).error_details_),
                base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
                    &raw mut args as *mut DirectHandle<Object>,
                    num_args as usize,
                )
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            ),
        );
        Isolate::ThrowAt(isolate, error, &raw mut location);
    }

    pub unsafe fn FormatErrorMessageForTest(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<String_> {
        PendingCompilationErrorHandler_MessageDetails::Prepare_Isolate(&raw mut (*this).error_details_, isolate);
        let mut num_args: i32 = 0;
        let mut args = rt::room!(
            [DirectHandle<Object>; PendingCompilationErrorHandler_MessageDetails::kMaxArgumentCount as usize]
        );
        rt::construct_array(&raw mut args as *mut DirectHandle<Object>, rt::len(&raw const args), |e_1| {
            *e_1 = DirectHandle::<Object>::new()
        });
        while num_args < PendingCompilationErrorHandler_MessageDetails::kMaxArgumentCount {
            *(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize) =
                DirectHandle::<Object>::new_T_669::<String_>(PendingCompilationErrorHandler_MessageDetails::ArgString(
                    &raw const (*this).error_details_,
                    isolate,
                    num_args,
                ));
            if (*(&raw mut args as *mut DirectHandle<Object>).offset(num_args as isize)).is_null() {
                break;
            }
            num_args = num_args.wrapping_add(1);
        }
        MessageFormatter::Format(
            isolate,
            PendingCompilationErrorHandler_MessageDetails::message(&raw const (*this).error_details_),
            base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
                &raw mut args as *mut DirectHandle<Object>,
                num_args as usize,
            )
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
    }
}

/// Helper class for handling pending compilation errors consistently in various
/// compilation phases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingCompilationErrorHandler {
    pub has_pending_error_: bool,
    pub stack_overflow_: bool,
    pub unidentifiable_error_: bool,
    pub error_details_: PendingCompilationErrorHandler_MessageDetails,
    pub warning_messages_: forward_list<PendingCompilationErrorHandler_MessageDetails>,
}

impl rt::Destroy for PendingCompilationErrorHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PendingCompilationErrorHandler) { PendingCompilationErrorHandler::dtor(this) }
}

impl PendingCompilationErrorHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <forward_list<PendingCompilationErrorHandler_MessageDetails>>::__Cr_dtor_10cd7(
            &raw mut (*this).warning_messages_,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            has_pending_error_: false,
            stack_overflow_: false,
            unidentifiable_error_: false,
            error_details_: PendingCompilationErrorHandler_MessageDetails::new(),
            warning_messages_: <forward_list<PendingCompilationErrorHandler_MessageDetails>>::new(),
        }
    }

    #[inline]
    pub unsafe fn stack_overflow(this: *const Self) -> bool { (*this).stack_overflow_ }

    #[inline]
    pub unsafe fn set_stack_overflow(this: *mut Self) {
        (*this).has_pending_error_ = true;
        (*this).stack_overflow_ = true;
    }

    #[inline]
    pub unsafe fn has_pending_error(this: *const Self) -> bool { (*this).has_pending_error_ }

    #[inline]
    pub unsafe fn has_pending_warnings(this: *const Self) -> bool {
        !<forward_list<PendingCompilationErrorHandler_MessageDetails>>::__Cr_empty_const_de1f1(
            &raw const (*this).warning_messages_,
        )
    }

    #[inline]
    pub unsafe fn set_unidentifiable_error(this: *mut Self) {
        (*this).has_pending_error_ = true;
        (*this).unidentifiable_error_ = true;
    }

    #[inline]
    pub unsafe fn clear_unidentifiable_error(this: *mut Self) {
        (*this).has_pending_error_ = false;
        (*this).unidentifiable_error_ = false;
    }

    #[inline]
    pub unsafe fn has_error_unidentifiable_by_preparser(this: *const Self) -> bool { (*this).unidentifiable_error_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingCompilationErrorHandler_MessageDetails {
    pub start_position_: i32,
    pub end_position_: i32,
    pub message_: MessageTemplate,
    pub args_: [PendingCompilationErrorHandler_MessageDetails_MessageArgument;
        PendingCompilationErrorHandler_MessageDetails::kMaxArgumentCount as usize],
}

impl PendingCompilationErrorHandler_MessageDetails {
    pub const kMaxArgumentCount: i32 = 3;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            start_position_: -1,
            end_position_: -1,
            message_: message_template::kNone,
            args_: {
                let mut v_1 = rt::room!([PendingCompilationErrorHandler_MessageDetails_MessageArgument; 3]);
                rt::construct_array(
                    &raw mut v_1 as *mut PendingCompilationErrorHandler_MessageDetails_MessageArgument,
                    rt::len(&raw const v_1),
                    |e_2| *e_2 = PendingCompilationErrorHandler_MessageDetails_MessageArgument::new(),
                );
                v_1
            },
        }
    }

    #[inline]
    pub unsafe fn new_i32_i32_MessageTemplate_AstRawString_ptr(
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
    ) -> Self {
        Self {
            start_position_: start_position,
            end_position_: end_position,
            message_: message,
            args_: [
                PendingCompilationErrorHandler_MessageDetails_MessageArgument::new_AstRawString_ptr(arg0),
                PendingCompilationErrorHandler_MessageDetails_MessageArgument::new(),
                PendingCompilationErrorHandler_MessageDetails_MessageArgument::new(),
            ],
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const i8,
    ) {
        (*this).start_position_ = start_position;
        (*this).end_position_ = end_position;
        (*this).message_ = message;
        (*this).args_ = [
            PendingCompilationErrorHandler_MessageDetails_MessageArgument::new_AstRawString_ptr(arg0),
            PendingCompilationErrorHandler_MessageDetails_MessageArgument::new_i8_ptr(arg1),
            PendingCompilationErrorHandler_MessageDetails_MessageArgument::new(),
        ];
    }

    #[inline]
    pub unsafe fn ctor_AstRawString_ptr(
        this: *mut Self,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const AstRawString,
        arg1: *const AstRawString,
        arg2: *const i8,
    ) {
        (*this).start_position_ = start_position;
        (*this).end_position_ = end_position;
        (*this).message_ = message;
        (*this).args_ = [
            PendingCompilationErrorHandler_MessageDetails_MessageArgument::new_AstRawString_ptr(arg0),
            PendingCompilationErrorHandler_MessageDetails_MessageArgument::new_AstRawString_ptr(arg1),
            PendingCompilationErrorHandler_MessageDetails_MessageArgument::new_i8_ptr(arg2),
        ];
    }

    #[inline]
    pub unsafe fn new_i32_i32_MessageTemplate_i8_ptr(
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg0: *const i8,
    ) -> Self {
        Self {
            start_position_: start_position,
            end_position_: end_position,
            message_: message,
            args_: [
                PendingCompilationErrorHandler_MessageDetails_MessageArgument::new_i8_ptr(arg0),
                PendingCompilationErrorHandler_MessageDetails_MessageArgument::new(),
                PendingCompilationErrorHandler_MessageDetails_MessageArgument::new(),
            ],
        }
    }

    #[inline]
    pub unsafe fn start_pos(this: *const Self) -> i32 { (*this).start_position_ }

    #[inline]
    pub unsafe fn message(this: *const Self) -> MessageTemplate { (*this).message_ }
}

pub type PendingCompilationErrorHandler_MessageDetails_Type = u32;
impl PendingCompilationErrorHandler_MessageDetails {
    pub const kNone: PendingCompilationErrorHandler_MessageDetails_Type = 0;
    pub const kAstRawString: PendingCompilationErrorHandler_MessageDetails_Type = 1;
    pub const kConstCharString: PendingCompilationErrorHandler_MessageDetails_Type = 2;
    pub const kMainThreadHandle: PendingCompilationErrorHandler_MessageDetails_Type = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingCompilationErrorHandler_MessageDetails_MessageArgument {
    pub ast_string: *const AstRawString,
    pub type_: PendingCompilationErrorHandler_MessageDetails_Type,
}

impl PendingCompilationErrorHandler_MessageDetails_MessageArgument {
    #[inline(always)]
    pub unsafe fn c_string(&self) -> *mut *const i8 { &raw const *self as *mut *const i8 }

    #[inline(always)]
    pub unsafe fn js_string(&self) -> *mut Handle<String_> { &raw const *self as *mut Handle<String_> }
}

impl PendingCompilationErrorHandler_MessageDetails_MessageArgument {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            ast_string: std::ptr::null::<AstRawString>(),
            type_: PendingCompilationErrorHandler_MessageDetails::kNone,
        }
    }

    #[inline]
    pub unsafe fn new_AstRawString_ptr(s: *const AstRawString) -> Self {
        Self {
            ast_string: s,
            type_: if s.is_null() {
                PendingCompilationErrorHandler_MessageDetails::kNone
            } else {
                PendingCompilationErrorHandler_MessageDetails::kAstRawString
            },
        }
    }

    #[inline]
    pub unsafe fn new_i8_ptr(s: *const i8) -> Self {
        let mut this = Self {
            ast_string: std::ptr::null::<AstRawString>(),
            type_: if s.is_null() {
                PendingCompilationErrorHandler_MessageDetails::kNone
            } else {
                PendingCompilationErrorHandler_MessageDetails::kConstCharString
            },
        };
        *this.c_string() = s;
        this
    }
}
