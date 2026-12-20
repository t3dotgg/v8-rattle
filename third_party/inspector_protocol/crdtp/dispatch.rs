// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/dispatch.cc, third_party/inspector_protocol/crdtp/dispatch.h

use crate::lib::__functional::function::__Cr_function_fn_90cbb;
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_c930};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{unique_ptr_DomainDispatcher, unique_ptr_Serializable, unique_ptr_WeakPtr};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_make_pair_T_T_525_4eb0f, pair, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
};
use crate::lib::__vector::vector::{vector_3d19, vector_JsType, vector_pair_span_const_u8_span_const_u8};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{
    basic_string, memchr_void_ptr_i32_usize_a01e3, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_WeakPtr_ptr;
use crate::src::copies::lib::__algorithm::inplace_merge::{inplace_merge_98aa, inplace_merge_a3f6};
use crate::src::copies::lib::__functional::function::swap_void_i32_37fb;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_Notification_d77c, make_unique_ProtocolError_DispatchResponse_0, make_unique_Response_i32_ref_dadf,
    make_unique_WeakPtr_0,
};
use crate::third_party::inspector_protocol::crdtp::cbor::{CBORTokenizer, CheckCBORMessage, NewCBOREncoder, cbor_token_tag};
use crate::third_party::inspector_protocol::crdtp::find_by_first::{FindByFirst, FindByFirst_T};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler_vtable;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerState;
use crate::third_party::inspector_protocol::crdtp::serializable::{Serializable, Serializable_vtable};
use crate::third_party::inspector_protocol::crdtp::span::{
    MakeSpan, SpanEquals_span_const_u8, SpanFrom, SpanFrom_T, SpanFrom_string_ref, SpanLessThan_span_const_u8,
};
use crate::third_party::inspector_protocol::crdtp::status::{Status, error};

impl DispatchResponse {
    // =============================================================================
    // DispatchResponse - Error status and chaining / fall through
    // =============================================================================

    pub unsafe fn Success(ret: *mut Self) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::SUCCESS;
        core::mem::forget(_result);
    }

    pub unsafe fn FallThrough(ret: *mut Self) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::FALL_THROUGH;
        core::mem::forget(_result);
    }

    pub unsafe fn FallThrough_string(ret: *mut Self, associated_data: *mut basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::FALL_THROUGH;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message_, associated_data);
        core::mem::forget(_result);
    }

    /// Indicates that a message could not be parsed. E.g., malformed JSON.
    pub unsafe fn ParseError(ret: *mut Self, message: *mut basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::PARSE_ERROR;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message_, message);
        core::mem::forget(_result);
    }

    /// Indicates that a request is lacking required top-level properties
    /// ('id', 'method'), has top-level properties of the wrong type, or has
    /// unknown top-level properties.
    pub unsafe fn InvalidRequest(ret: *mut Self, message: *mut basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::INVALID_REQUEST;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message_, message);
        core::mem::forget(_result);
    }

    /// Indicates that a protocol method such as "Page.bringToFront" could not be
    /// dispatched because it's not known to the (domain) dispatcher.
    pub unsafe fn MethodNotFound(ret: *mut Self, message: *mut basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::METHOD_NOT_FOUND;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message_, message);
        core::mem::forget(_result);
    }

    /// Indicates that the params sent to a domain handler are invalid.
    pub unsafe fn InvalidParams(ret: *mut Self, message: *mut basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::INVALID_PARAMS;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message_, message);
        core::mem::forget(_result);
    }

    /// Used for application level errors, e.g. within protocol agents.
    pub unsafe fn InternalError(ret: *mut Self) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::INTERNAL_ERROR;
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ret).message_, c"Internal error".as_ptr());
        core::mem::forget(_result);
    }

    /// Used for application level errors, e.g. within protocol agents.
    pub unsafe fn ServerError(ret: *mut Self, message: *mut basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::SERVER_ERROR;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message_, message);
        core::mem::forget(_result);
    }

    /// Indicate that session with the id specified in the protocol message
    /// was not found (e.g. because it has already been detached).
    pub unsafe fn SessionNotFound(ret: *mut Self, message: *mut basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).code_ = dispatch_code::SESSION_NOT_FOUND;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).message_, message);
        core::mem::forget(_result);
    }
}

impl Dispatchable {
    /// This constructor parses the |serialized| message. If successful,
    /// |ok()| will yield |true|, and |Method()|, |SessionId()|, |CallId()|,
    /// |Params()| can be used to access, the extracted contents. Otherwise,
    /// |ok()| will yield |false|, and |DispatchError()| can be
    /// used to send a response or notification to the client.
    /// |associated_data| would be passed as is to handler methods that were
    /// configured as those willing to receive it.
    /// |fallthrough_callback|, if non-empty, will be invoked by the dispatcher
    /// if no handler was found or if the handler chose to fall through,
    /// and can be used to pass command to be handled elsewhere.
    /// Note that in case of an async command, fallthrough_callback may be invoked
    /// asynchronously.
    /// =============================================================================
    /// Dispatchable - a shallow parser for CBOR encoded DevTools messages
    /// =============================================================================
    pub unsafe fn ctor(
        this: *mut Self,
        serialized: __Cr_span_af3c9<u8, *const u8>,
        associated_data: basic_string_view<i8, char_traits_i8>,
        fallthrough_callback: *mut __Cr_function_fn_90cbb,
    ) {
        (*this).serialized_ = serialized;
        (*this).status_ = Status::new();
        (*this).has_call_id_ = false;
        (*this).method_ = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        (*this).params_seen_ = false;
        (*this).params_ = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        (*this).session_id_ = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        (*this).associated_data_ = associated_data;
        (*this).fallthrough_callback_ = __Cr_function_fn_90cbb::__Cr_new_function_fn_ref_4fbd1(fallthrough_callback);
        let s = CheckCBORMessage(serialized);
        if !s.ok() {
            (*this).status_ = Status::new_Error(error::MESSAGE_MUST_BE_AN_OBJECT, s.pos);
            return;
        }
        rt::local!(tokenizer, CBORTokenizer);
        CBORTokenizer::ctor(tokenizer, serialized);
        let _tokenizer = rt::guard(tokenizer);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ERROR_VALUE {
            (*this).status_ = CBORTokenizer::Status(tokenizer);
            return;
        }
        // We checked for the envelope start byte above, so the tokenizer
        // must agree here, since it's not an error.
        // Before we enter the envelope, we save the position that we
        // expect to see after we're done parsing the envelope contents.
        // This way we can compare and produce an error if the contents
        // didn't fit exactly into the envelope length.
        let pos_past_envelope = CBORTokenizer::Status(tokenizer)
            .pos
            .wrapping_add((*CBORTokenizer::GetEnvelopeHeader(tokenizer)).outer_size());
        CBORTokenizer::EnterEnvelope(tokenizer);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ERROR_VALUE {
            (*this).status_ = CBORTokenizer::Status(tokenizer);
            return;
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::MAP_START {
            (*this).status_ = Status::new_Error(error::MESSAGE_MUST_BE_AN_OBJECT, CBORTokenizer::Status(tokenizer).pos);
            return;
        }
        CBORTokenizer::Next(tokenizer); // Now we should be pointed at the map key.
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            match CBORTokenizer::TokenTag(tokenizer) {
                cbor_token_tag::DONE => {
                    (*this).status_ =
                        Status::new_Error(error::CBOR_UNEXPECTED_EOF_IN_MAP, CBORTokenizer::Status(tokenizer).pos);
                    return;
                }
                cbor_token_tag::ERROR_VALUE => {
                    (*this).status_ = CBORTokenizer::Status(tokenizer);
                    return;
                }
                cbor_token_tag::STRING8 => {
                    if !Self::MaybeParseProperty(this, tokenizer) {
                        return;
                    }
                }
                _ => {
                    // We require the top-level keys to be UTF8 (US-ASCII in practice).
                    (*this).status_ =
                        Status::new_Error(error::CBOR_INVALID_MAP_KEY, CBORTokenizer::Status(tokenizer).pos);
                    return;
                }
            }
        }
        CBORTokenizer::Next(tokenizer);
        if !(*this).has_call_id_ {
            (*this).status_ =
                Status::new_Error(error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY, CBORTokenizer::Status(tokenizer).pos);
            return;
        }
        if (*this).method_.empty() {
            (*this).status_ = Status::new_Error(
                error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY,
                CBORTokenizer::Status(tokenizer).pos,
            );
            return;
        }
        // The contents of the envelope parsed OK, now check that we're at
        // the expected position.
        if pos_past_envelope != CBORTokenizer::Status(tokenizer).pos {
            (*this).status_ =
                Status::new_Error(error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, CBORTokenizer::Status(tokenizer).pos);
            return;
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::DONE {
            (*this).status_ = Status::new_Error(error::CBOR_TRAILING_JUNK, CBORTokenizer::Status(tokenizer).pos);
        }
    }

    /// Yields true if parsing was successful. This is cheaper than calling
    /// ::DispatchError().
    pub unsafe fn ok(this: *const Self) -> bool { (*this).status_.ok() }

    /// If !ok(), returns a DispatchResponse with appropriate code and error
    /// which can be sent to the client as a response or notification.
    pub unsafe fn DispatchError(ret: *mut DispatchResponse, this: *const Self) {
        // TODO(johannes): Replace with DCHECK / similar?
        if (*this).status_.ok() {
            DispatchResponse::Success(ret);
            return;
        }
        if (*this).status_.IsMessageError() {
            {
                rt::temp!(t_1, basic_string<i8>);
                Status::Message(t_1.p(), &raw const (*this).status_);
                DispatchResponse::InvalidRequest(ret, t_1.live());
            }
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            Status::ToASCIIString(t_2.p(), &raw const (*this).status_);
            DispatchResponse::ParseError(ret, t_2.live());
        }
    }

    pub unsafe fn MaybeParseProperty(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        let property_name = CBORTokenizer::GetString8(tokenizer);
        if SpanEquals_span_const_u8(SpanFrom(c"id".as_ptr()), property_name) {
            return Self::MaybeParseCallId(this, tokenizer);
        }
        if SpanEquals_span_const_u8(SpanFrom(c"method".as_ptr()), property_name) {
            return Self::MaybeParseMethod(this, tokenizer);
        }
        if SpanEquals_span_const_u8(SpanFrom(c"params".as_ptr()), property_name) {
            return Self::MaybeParseParams(this, tokenizer);
        }
        if SpanEquals_span_const_u8(SpanFrom(c"sessionId".as_ptr()), property_name) {
            return Self::MaybeParseSessionId(this, tokenizer);
        }
        (*this).status_ = Status::new_Error(error::MESSAGE_HAS_UNKNOWN_PROPERTY, CBORTokenizer::Status(tokenizer).pos);
        false
    }

    pub unsafe fn MaybeParseCallId(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if (*this).has_call_id_ {
            (*this).status_ = Status::new_Error(error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::Status(tokenizer).pos);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::INT32 {
            (*this).status_ =
                Status::new_Error(error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY, CBORTokenizer::Status(tokenizer).pos);
            return false;
        }
        (*this).call_id_ = CBORTokenizer::GetInt32(tokenizer);
        (*this).has_call_id_ = true;
        CBORTokenizer::Next(tokenizer);
        true
    }

    pub unsafe fn MaybeParseMethod(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if !(*this).method_.empty() {
            (*this).status_ = Status::new_Error(error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::Status(tokenizer).pos);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STRING8 {
            (*this).status_ = Status::new_Error(
                error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY,
                CBORTokenizer::Status(tokenizer).pos,
            );
            return false;
        }
        (*this).method_ = CBORTokenizer::GetString8(tokenizer);
        CBORTokenizer::Next(tokenizer);
        true
    }

    pub unsafe fn MaybeParseParams(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if (*this).params_seen_ {
            (*this).status_ = Status::new_Error(error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::Status(tokenizer).pos);
            return false;
        }
        (*this).params_seen_ = true;
        CBORTokenizer::Next(tokenizer);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::NULL_VALUE {
            CBORTokenizer::Next(tokenizer);
            return true;
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ENVELOPE {
            (*this).status_ =
                Status::new_Error(error::MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY, CBORTokenizer::Status(tokenizer).pos);
            return false;
        }
        (*this).params_ = CBORTokenizer::GetEnvelope(tokenizer);
        CBORTokenizer::Next(tokenizer);
        true
    }

    pub unsafe fn MaybeParseSessionId(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if !(*this).session_id_.empty() {
            (*this).status_ = Status::new_Error(error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::Status(tokenizer).pos);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STRING8 {
            (*this).status_ = Status::new_Error(
                error::MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY,
                CBORTokenizer::Status(tokenizer).pos,
            );
            return false;
        }
        (*this).session_id_ = CBORTokenizer::GetString8(tokenizer);
        CBORTokenizer::Next(tokenizer);
        true
    }

    /// Takes the fallthrough callback, if any.
    pub unsafe fn TakeFallthroughCallback(ret: *mut __Cr_function_fn_90cbb, this: *mut Self) {
        *ret = __Cr_function_fn_90cbb::__Cr_new_0b0d5();
        let _result = rt::guard(ret);
        swap_void_i32_37fb(ret, &raw mut (*this).fallthrough_callback_);
        core::mem::forget(_result);
    }

    /// Takes the fallthrough callback and dispatches it with stored
    /// call/method/message. The associated_data is passed through to
    /// the other handling layer (not to be confused with the member
    /// associated_data which is the one to be passed to handlers
    /// during current dispatch).
    pub unsafe fn DispatchFallThrough(this: *mut Self, associated_data: *const basic_string<i8>) {
        {
            rt::temp!(t_1, __Cr_function_fn_90cbb);
            Self::TakeFallthroughCallback(t_1.p(), this);
            __Cr_function_fn_90cbb::call_i32(
                t_1.live(),
                (*this).call_id_,
                (*this).method_,
                (*this).serialized_,
                <basic_string<i8>>::to_string_view(associated_data),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolError_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolError, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ProtocolError),
    pub delete: unsafe fn(*mut ProtocolError),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolError {
    pub base: Serializable,
    pub dispatch_response_: DispatchResponse,
    pub data_: basic_string<i8>,
    pub call_id_: i32,
    pub has_call_id_: bool,
}

pub static ProtocolError_VTABLE: rt::Const<(rt::VTable<ProtocolError_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolError_vtable {
        AppendSerialized: ProtocolError::AppendSerialized,
        destroy: ProtocolError::dtor,
        delete: |p0| unsafe {
            ProtocolError::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolError {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ProtocolError_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).data_);
        DispatchResponse::dtor(&raw mut (*this).dispatch_response_);
        Serializable::dtor(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, dispatch_response: *mut DispatchResponse) {
        *(this as *mut Serializable) = Serializable::new();
        (*this).base.vptr = &raw const ProtocolError_VTABLE.0.0.slots as *const rt::Table;
        DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(
            &raw mut (*this).dispatch_response_,
            dispatch_response,
        );
        <basic_string<i8>>::ctor(&raw mut (*this).data_);
        (*this).call_id_ = 0;
        (*this).has_call_id_ = false;
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        let mut status = Status::new();
        let mut encoder = NewCBOREncoder(out, &raw mut status);
        let _encoder = rt::guard(&raw mut encoder);
        let this_1 = encoder.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        if (*this).has_call_id_ {
            let this_2 = encoder.op_arrow();
            ((**(this_2 as *const *const ParserHandler_vtable)).HandleString8)(this_2, SpanFrom(c"id".as_ptr()));
            let this_3 = encoder.op_arrow();
            ((**(this_3 as *const *const ParserHandler_vtable)).HandleInt32)(this_3, (*this).call_id_);
        }
        let this_4 = encoder.op_arrow();
        ((**(this_4 as *const *const ParserHandler_vtable)).HandleString8)(this_4, SpanFrom(c"error".as_ptr()));
        let this_5 = encoder.op_arrow();
        ((**(this_5 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_5);
        let this_6 = encoder.op_arrow();
        ((**(this_6 as *const *const ParserHandler_vtable)).HandleString8)(this_6, SpanFrom(c"code".as_ptr()));
        let this_7 = encoder.op_arrow();
        ((**(this_7 as *const *const ParserHandler_vtable)).HandleInt32)(
            this_7,
            DispatchResponse::Code(&raw const (*this).dispatch_response_),
        );
        let this_8 = encoder.op_arrow();
        ((**(this_8 as *const *const ParserHandler_vtable)).HandleString8)(this_8, SpanFrom(c"message".as_ptr()));
        let this_9 = encoder.op_arrow();
        ((**(this_9 as *const *const ParserHandler_vtable)).HandleString8)(
            this_9,
            SpanFrom_string_ref(DispatchResponse::Message(&raw const (*this).dispatch_response_)),
        );
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).data_) {
            let this_10 = encoder.op_arrow();
            ((**(this_10 as *const *const ParserHandler_vtable)).HandleString8)(this_10, SpanFrom(c"data".as_ptr()));
            let this_11 = encoder.op_arrow();
            ((**(this_11 as *const *const ParserHandler_vtable)).HandleString8)(
                this_11,
                SpanFrom_string_ref(&raw const (*this).data_),
            );
        }
        let this_12 = encoder.op_arrow();
        ((**(this_12 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_12);
        let this_13 = encoder.op_arrow();
        ((**(this_13 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_13);
    }

    #[inline]
    pub unsafe fn SetCallId(this: *mut Self, call_id: i32) {
        (*this).has_call_id_ = true;
        (*this).call_id_ = call_id;
    }

    #[inline]
    pub unsafe fn SetData(this: *mut Self, data: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).data_, data);
    }
}

// =============================================================================
// Helpers for creating protocol cresponses and notifications.
// =============================================================================

// The resulting notifications can be sent to a protocol client,
// usually via a FrontendChannel (see frontend_channel.h).

// =============================================================================
// Helpers for creating protocol cresponses and notifications.
// =============================================================================

pub unsafe fn CreateErrorResponse(call_id: i32, dispatch_response: *mut DispatchResponse) -> unique_ptr_Serializable {
    let mut protocol_error = make_unique_ProtocolError_DispatchResponse_0(dispatch_response);
    let _protocol_error = rt::guard(&raw mut protocol_error);
    ProtocolError::SetCallId(protocol_error.op_arrow(), call_id);
    unique_ptr_Serializable::__Cr_new_T_192_5224d::<ProtocolError>(&raw mut protocol_error)
}

pub unsafe fn CreateErrorResponse_DeserializerState_ref(
    call_id: i32,
    dispatch_response: *mut DispatchResponse,
    state: *const DeserializerState,
) -> unique_ptr_Serializable {
    let mut protocol_error = make_unique_ProtocolError_DispatchResponse_0(dispatch_response);
    let _protocol_error = rt::guard(&raw mut protocol_error);
    ProtocolError::SetCallId(protocol_error.op_arrow(), call_id);
    // TODO(caseq): should we plumb the call name here?
    {
        rt::temp!(t_1, basic_string<i8>);
        ProtocolError::SetData(protocol_error.op_arrow(), {
            DeserializerState::ErrorMessage(t_1.p(), state, MakeSpan::<7>(c"params".as_ptr() as *const [i8; 7]));
            t_1.live()
        });
    }
    unique_ptr_Serializable::__Cr_new_T_192_5224d::<ProtocolError>(&raw mut protocol_error)
}

pub unsafe fn CreateErrorNotification(dispatch_response: *mut DispatchResponse) -> unique_ptr_Serializable {
    unique_ptr_Serializable::__Cr_new_T_192_5224d::<ProtocolError>(
        &mut rt::scoped(make_unique_ProtocolError_DispatchResponse_0(dispatch_response)).0,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response_vtable {
    pub AppendSerialized: unsafe fn(*const Response, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Response),
    pub delete: unsafe fn(*mut Response),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response {
    pub base: Serializable,
    pub call_id_: i32,
    pub params_: unique_ptr_Serializable,
}

pub static Response_VTABLE: rt::Const<(rt::VTable<Response_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Response_vtable {
        AppendSerialized: Response::AppendSerialized,
        destroy: Response::dtor,
        delete: |p0| unsafe {
            Response::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Response {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Response_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Serializable::__Cr_dtor_22eae(&raw mut (*this).params_);
        Serializable::dtor(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn new(call_id: i32, mut params: unique_ptr_Serializable) -> Self {
        let _params = rt::guard(&raw mut params);
        let mut this = Self {
            base: Serializable::new(),
            call_id_: call_id,
            params_: unique_ptr_Serializable::new(&raw mut params),
        };
        this.base.vptr = &raw const Response_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        let mut status = Status::new();
        let mut encoder = NewCBOREncoder(out, &raw mut status);
        let _encoder = rt::guard(&raw mut encoder);
        let this_1 = encoder.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        let this_2 = encoder.op_arrow();
        ((**(this_2 as *const *const ParserHandler_vtable)).HandleString8)(this_2, SpanFrom(c"id".as_ptr()));
        let this_3 = encoder.op_arrow();
        ((**(this_3 as *const *const ParserHandler_vtable)).HandleInt32)(this_3, (*this).call_id_);
        let this_4 = encoder.op_arrow();
        ((**(this_4 as *const *const ParserHandler_vtable)).HandleString8)(this_4, SpanFrom(c"result".as_ptr()));
        if (*this).params_.to_bool() {
            let this_5 = (*this).params_.op_arrow() as *const Serializable;
            ((**(this_5 as *const *const Serializable_vtable)).AppendSerialized)(this_5, out);
        } else {
            let this_6 = encoder.op_arrow();
            ((**(this_6 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_6);
            let this_7 = encoder.op_arrow();
            ((**(this_7 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_7);
        }
        let this_8 = encoder.op_arrow();
        ((**(this_8 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notification_vtable {
    pub AppendSerialized: unsafe fn(*const Notification, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Notification),
    pub delete: unsafe fn(*mut Notification),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notification {
    pub base: Serializable,
    pub method_: *const i8,
    pub params_: unique_ptr_Serializable,
}

pub static Notification_VTABLE: rt::Const<(rt::VTable<Notification_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Notification_vtable {
        AppendSerialized: Notification::AppendSerialized,
        destroy: Notification::dtor,
        delete: |p0| unsafe {
            Notification::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Notification {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Notification_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Serializable::__Cr_dtor_22eae(&raw mut (*this).params_);
        Serializable::dtor(this as *mut Serializable);
    }

    #[inline]
    pub unsafe fn new(method: *const i8, mut params: unique_ptr_Serializable) -> Self {
        let _params = rt::guard(&raw mut params);
        let mut this =
            Self { base: Serializable::new(), method_: method, params_: unique_ptr_Serializable::new(&raw mut params) };
        this.base.vptr = &raw const Notification_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        let mut status = Status::new();
        let mut encoder = NewCBOREncoder(out, &raw mut status);
        let _encoder = rt::guard(&raw mut encoder);
        let this_1 = encoder.op_arrow();
        ((**(this_1 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_1);
        let this_2 = encoder.op_arrow();
        ((**(this_2 as *const *const ParserHandler_vtable)).HandleString8)(this_2, SpanFrom(c"method".as_ptr()));
        let this_3 = encoder.op_arrow();
        ((**(this_3 as *const *const ParserHandler_vtable)).HandleString8)(this_3, SpanFrom((*this).method_));
        let this_4 = encoder.op_arrow();
        ((**(this_4 as *const *const ParserHandler_vtable)).HandleString8)(this_4, SpanFrom(c"params".as_ptr()));
        if (*this).params_.to_bool() {
            let this_5 = (*this).params_.op_arrow() as *const Serializable;
            ((**(this_5 as *const *const Serializable_vtable)).AppendSerialized)(this_5, out);
        } else {
            let this_6 = encoder.op_arrow();
            ((**(this_6 as *const *const ParserHandler_vtable)).HandleMapBegin)(this_6);
            let this_7 = encoder.op_arrow();
            ((**(this_7 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_7);
        }
        let this_8 = encoder.op_arrow();
        ((**(this_8 as *const *const ParserHandler_vtable)).HandleMapEnd)(this_8);
    }
}

pub unsafe fn CreateResponse(call_id: i32, mut params: unique_ptr_Serializable) -> unique_ptr_Serializable {
    let _params = rt::guard(&raw mut params);
    unique_ptr_Serializable::__Cr_new_T_192_5224d::<Response>(
        &mut rt::scoped(make_unique_Response_i32_ref_dadf(call_id, &raw mut params)).0,
    )
}

pub unsafe fn CreateNotification(method: *const i8, mut params: unique_ptr_Serializable) -> unique_ptr_Serializable {
    let _params = rt::guard(&raw mut params);
    unique_ptr_Serializable::__Cr_new_T_192_5224d::<Notification>(
        &mut rt::scoped(make_unique_Notification_d77c(method, &raw mut params)).0,
    )
}

impl DomainDispatcher_WeakPtr {
    /// =============================================================================
    /// DomainDispatcher - Dispatching betwen protocol methods within a domain.
    /// =============================================================================
    pub unsafe fn ctor(this: *mut Self, dispatcher: *mut DomainDispatcher) { (*this).dispatcher_ = dispatcher; }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).dispatcher_.is_null() {
            unordered_set_WeakPtr_ptr::__Cr_erase_T_df66b(&raw mut (*(*this).dispatcher_).weak_ptrs_, &{ this });
        }
    }
}

impl DomainDispatcher_Callback {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const DomainDispatcher_Callback_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_90cbb::__Cr_dtor_1049c(&raw mut (*this).fallthrough_callback_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).message_);
        unique_ptr_WeakPtr::__Cr_dtor_bf022(&raw mut (*this).backend_impl_);
    }

    pub unsafe fn dispose(this: *mut Self) {
        unique_ptr_WeakPtr::__Cr_op_assign_mutrtcvoid_cfcc1(
            &raw mut (*this).backend_impl_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    /// |method| must point at static storage (a C++ string literal in practice).
    pub unsafe fn ctor(this: *mut Self, mut backend_impl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        (*this).vptr = &raw const DomainDispatcher_Callback_VTABLE.0.0.slots as *const rt::Table;
        (*this).backend_impl_ = unique_ptr_WeakPtr::new(&raw mut backend_impl);
        (*this).call_id_ = Dispatchable::CallId(dispatchable);
        (*this).method_ = Dispatchable::Method(dispatchable);
        vector_JsType::__Cr_ctor_T_T_211_49019(
            &raw mut (*this).message_,
            Dispatchable::Serialized(dispatchable).begin(),
            Dispatchable::Serialized(dispatchable).__Cr_end_const_2c54d(),
        );
        Dispatchable::TakeFallthroughCallback(&raw mut (*this).fallthrough_callback_, dispatchable);
    }

    pub unsafe fn sendIfActive(
        this: *mut Self,
        mut partialMessage: unique_ptr_Serializable,
        response: *const DispatchResponse,
    ) {
        let _partialMessage = rt::guard(&raw mut partialMessage);
        if !(*this).backend_impl_.to_bool() || DomainDispatcher_WeakPtr::get((*this).backend_impl_.op_arrow()).is_null()
        {
            return;
        }
        DomainDispatcher::sendResponse(
            DomainDispatcher_WeakPtr::get((*this).backend_impl_.op_arrow()),
            (*this).call_id_,
            response,
            unique_ptr_Serializable::new(&raw mut partialMessage),
        );
        unique_ptr_WeakPtr::__Cr_op_assign_mutrtcvoid_cfcc1(
            &raw mut (*this).backend_impl_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    pub unsafe fn fallThroughIfActive(this: *mut Self) {
        if !(*this).backend_impl_.to_bool() || DomainDispatcher_WeakPtr::get((*this).backend_impl_.op_arrow()).is_null()
        {
            return;
        }
        // Fallthrough callback may be retaining session which outlives backend.
        // TODO(caseq): handle fall-through associated data for async callbacks.
        __Cr_function_fn_90cbb::call_i32(
            &raw const (*this).fallthrough_callback_,
            (*this).call_id_,
            (*this).method_,
            SpanFrom_T::<u8>(&raw const (*this).message_),
            basic_string_view::<i8, char_traits_i8>::new(),
        );
        __Cr_function_fn_90cbb::op_assign(&raw mut (*this).fallthrough_callback_, std::ptr::null_mut::<rt::c_void>());
        unique_ptr_WeakPtr::__Cr_op_assign_mutrtcvoid_cfcc1(
            &raw mut (*this).backend_impl_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl DomainDispatcher {
    pub unsafe fn ctor(this: *mut Self, frontendChannel: *mut FrontendChannel) {
        (*this).vptr = &raw const DomainDispatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).frontend_channel_ = frontendChannel;
        (*this).weak_ptrs_ = unordered_set_WeakPtr_ptr::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const DomainDispatcher_VTABLE.0.0.slots as *const rt::Table;
        Self::clearFrontend(this);
        unordered_set_WeakPtr_ptr::__Cr_dtor_eee2f(&raw mut (*this).weak_ptrs_);
    }

    /// Sends a response to the client via the channel.
    pub unsafe fn sendResponse(
        this: *mut Self,
        call_id: i32,
        response: *const DispatchResponse,
        mut result: unique_ptr_Serializable,
    ) {
        let _result = rt::guard(&raw mut result);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializable = unique_ptr_Serializable::new_157();
        let _serializable = rt::guard(&raw mut serializable);
        if DispatchResponse::IsError(response) {
            {
                rt::temp!(t_1, DispatchResponse);
                rt::temp!(t_2, unique_ptr_Serializable);
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_b561a(t_1.p(), response);
                *t_2.p() = CreateErrorResponse(call_id, t_1.live());
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(&raw mut serializable, t_2.live());
            }
        } else {
            unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                &raw mut serializable,
                &mut rt::scoped(CreateResponse(call_id, unique_ptr_Serializable::new(&raw mut result))).0,
            );
        }
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolResponse)(
            (*this).frontend_channel_,
            call_id,
            rt::same_bytes(unique_ptr_Serializable::new(&raw mut serializable)),
        );
    }

    pub unsafe fn ReportInvalidParams(
        this: *mut Self,
        dispatchable: *const Dispatchable,
        state: *const DeserializerState,
    ) {
        if !(*this).frontend_channel_.is_null() {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, DispatchResponse);
                ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolResponse)(
                    (*this).frontend_channel_,
                    Dispatchable::CallId(dispatchable),
                    rt::same_bytes(CreateErrorResponse_DeserializerState_ref(
                        Dispatchable::CallId(dispatchable),
                        {
                            DispatchResponse::InvalidParams(t_1.p(), {
                                <basic_string<i8>>::ctor_0(
                                    t_2.p(),
                                    c"Invalid parameters".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            });
                            t_1.live()
                        },
                        state,
                    )),
                );
            }
        }
    }

    pub unsafe fn clearFrontend(this: *mut Self) {
        (*this).frontend_channel_ = std::ptr::null_mut::<FrontendChannel>();
        let mut begin_1 = unordered_set_WeakPtr_ptr::__Cr_begin_aca29(&raw mut (*this).weak_ptrs_);
        let end_1 = unordered_set_WeakPtr_ptr::__Cr_end_58833(&raw mut (*this).weak_ptrs_);
        while __Cr_op_ne_T_T_abc4b::<*mut DomainDispatcher_WeakPtr, *mut DomainDispatcher_WeakPtr>(begin_1, end_1) {
            let weak = begin_1.op_deref();
            DomainDispatcher_WeakPtr::dispose(*weak);
            __hash_const_iterator_c930::op_inc(&raw mut begin_1);
        }
        unordered_set_WeakPtr_ptr::__Cr_clear_625cf(&raw mut (*this).weak_ptrs_);
    }

    pub unsafe fn weakPtr(this: *mut Self) -> unique_ptr_WeakPtr {
        let mut weak = make_unique_WeakPtr_0(this);
        let _weak = rt::guard(&raw mut weak);
        unordered_set_WeakPtr_ptr::__Cr_insert_T_f7975(&raw mut (*this).weak_ptrs_, &mut weak.get());
        core::mem::forget(_weak);
        weak
    }
}

impl UberDispatcher {
    /// |frontend_hannel| can't be nullptr.
    /// =============================================================================
    /// UberDispatcher - dispatches between domains (backends).
    /// =============================================================================
    pub unsafe fn ctor(this: *mut Self, frontend_channel: *mut FrontendChannel) {
        (*this).vptr = &raw const UberDispatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).frontend_channel_ = frontend_channel;
        (*this).redirects_ = vector_pair_span_const_u8_span_const_u8::new();
        (*this).dispatchers_ = vector_3d19::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UberDispatcher_VTABLE.0.0.slots as *const rt::Table;
        vector_3d19::__Cr_dtor_90dfd(&raw mut (*this).dispatchers_);
        vector_pair_span_const_u8_span_const_u8::__Cr_dtor_6810b(&raw mut (*this).redirects_);
    }
}

pub const kNotFound: usize = usize::MAX;

pub unsafe fn DotIdx(method: __Cr_span_af3c9<u8, *const u8>) -> usize {
    let p = memchr_void_ptr_i32_usize_a01e3(method.data() as *const rt::c_void, b'.' as i32, method.size());
    if !p.is_null() { rt::ptr_diff(p as *const u8, method.data()) as usize } else { kNotFound }
}

impl UberDispatcher {
    /// Dispatches the provided |dispatchable| considering all redirects and domain
    /// handlers registered with this uber dispatcher. Also see |DispatchResult|.
    /// |dispatchable.ok()| must hold - callers must check this separately and
    /// deal with errors.
    pub unsafe fn Dispatch(this: *mut Self, dispatchable: *mut Dispatchable) {
        let method = FindByFirst_T::<__Cr_span_af3c9<u8, *const u8>>(
            &raw const (*this).redirects_,
            Dispatchable::Method(dispatchable),
            /* default_value= */ Dispatchable::Method(dispatchable),
        );
        let dot_idx = DotIdx(method);
        if dot_idx != kNotFound {
            let domain = method.__Cr_subspan_usize_usize_const_b53e7(0, dot_idx);
            let command = method.__Cr_subspan_usize_usize_const_b53e7(dot_idx.wrapping_add(1), dynamic_extent);
            let dispatcher = FindByFirst::<DomainDispatcher>(&raw const (*this).dispatchers_, domain);
            if !dispatcher.is_null() {
                if ((**(dispatcher as *const *const DomainDispatcher_vtable)).Dispatch)(
                    dispatcher,
                    command,
                    dispatchable,
                ) {
                    return;
                }
            }
        }
        {
            rt::local!(fallthrough, __Cr_function_fn_90cbb);
            Dispatchable::TakeFallthroughCallback(fallthrough, dispatchable);
            let _fallthrough = rt::guard(fallthrough);
            if __Cr_function_fn_90cbb::to_bool(fallthrough) {
                __Cr_function_fn_90cbb::call_i32(
                    fallthrough,
                    Dispatchable::CallId(dispatchable),
                    Dispatchable::Method(dispatchable),
                    Dispatchable::Serialized(dispatchable),
                    basic_string_view::<i8, char_traits_i8>::new(),
                );
            } else {
                Self::SendMethodNotFound(this, Dispatchable::CallId(dispatchable), method);
            }
        }
    }

    pub unsafe fn SendMethodNotFound(this: *mut Self, call_id: i32, method: __Cr_span_af3c9<u8, *const u8>) {
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, DispatchResponse);
            ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolResponse)(
                (*this).frontend_channel_,
                call_id,
                rt::same_bytes(CreateErrorResponse(call_id, {
                    DispatchResponse::MethodNotFound(t_1.p(), {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"'".as_ptr(), {
                                    <basic_string<i8>>::ctor___wrap_iter_const_u8_ptr_0(
                                        t_4.p(),
                                        method.begin(),
                                        method.__Cr_end_const_2c54d(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_4.live()
                                });
                                t_3.live()
                            },
                            c"' wasn't found".as_ptr(),
                        );
                        t_2.live()
                    });
                    t_1.live()
                })),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstLessThan<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type FirstLessThan_span_const_u8 = FirstLessThan<__Cr_span_af3c9<u8, *const u8>>;

impl<T: Copy> FirstLessThan<T> {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        left: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
        right: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, (*right).first)
    }
}

impl UberDispatcher {
    /// Invoked from generated code for wiring domain backends; that is,
    /// connecting domain handlers to an uber dispatcher.
    /// See <domain-namespace>::Dispatcher::Wire(UberDispatcher*,Backend*).
    pub unsafe fn WireBackend(
        this: *mut Self,
        domain: __Cr_span_af3c9<u8, *const u8>,
        sorted_redirects: *const vector_pair_span_const_u8_span_const_u8,
        mut dispatcher: unique_ptr_DomainDispatcher,
    ) {
        let _dispatcher = rt::guard(&raw mut dispatcher);
        let it = vector_pair_span_const_u8_span_const_u8::insert_71e0(
            &raw mut (*this).redirects_,
            __wrap_iter::<*const pair_span_const_u8_span_const_u8>::new_T_56(
                vector_pair_span_const_u8_span_const_u8::end(&raw mut (*this).redirects_),
            ),
            vector_pair_span_const_u8_span_const_u8::begin_const(sorted_redirects),
            vector_pair_span_const_u8_span_const_u8::end_const(sorted_redirects),
        );
        inplace_merge_a3f6(
            vector_pair_span_const_u8_span_const_u8::begin(&raw mut (*this).redirects_),
            it,
            vector_pair_span_const_u8_span_const_u8::end(&raw mut (*this).redirects_),
            rt::zeroed!(FirstLessThan_span_const_u8),
        );
        let jt = vector_3d19::insert___wrap_iter_bf30(
            &raw mut (*this).dispatchers_,
            __wrap_iter::<*const pair_span_const_u8_f2cd>::new_T_56(vector_3d19::end(&raw mut (*this).dispatchers_)),
            &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<__Cr_span_af3c9<u8, *const u8>, DomainDispatcher>(
                domain,
                &raw mut dispatcher,
            ))
            .0,
        );
        inplace_merge_98aa(
            vector_3d19::begin(&raw mut (*this).dispatchers_),
            jt,
            vector_3d19::end(&raw mut (*this).dispatchers_),
            rt::zeroed!(FirstLessThan<unique_ptr_DomainDispatcher>),
        );
    }
}

/// =============================================================================
/// DispatchResponse - Error status and chaining / fall through
/// =============================================================================
pub type DispatchCode = i32;
pub mod dispatch_code {
    pub const SUCCESS: i32 = 1;
    pub const FALL_THROUGH: i32 = 2;
    /// For historical reasons, these error codes correspond to commonly used
    /// XMLRPC codes (e.g. see METHOD_NOT_FOUND in
    /// https://github.com/python/cpython/blob/main/Lib/xmlrpc/client.py).
    pub const PARSE_ERROR: i32 = -32700;
    pub const INVALID_REQUEST: i32 = -32600;
    pub const METHOD_NOT_FOUND: i32 = -32601;
    pub const INVALID_PARAMS: i32 = -32602;
    pub const INTERNAL_ERROR: i32 = -32603;
    pub const SERVER_ERROR: i32 = -32000;
    pub const SESSION_NOT_FOUND: i32 = SERVER_ERROR - 1;
}

/// Information returned by command handlers. Usually returned after command
/// execution attempts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponse {
    pub code_: DispatchCode,
    /// For error responses, a message describing the error.
    /// For fall-through responses, fall-through associated message.
    pub message_: basic_string<i8>,
}

impl rt::Destroy for DispatchResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut DispatchResponse) { DispatchResponse::dtor(this) }
}

impl DispatchResponse {
    #[inline]
    pub unsafe fn v8_crdtp_ctor_DispatchResponse_ref_b561a(this: *mut Self, p1: *const Self) {
        (*this).code_ = (*p1).code_;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).message_, &raw const (*p1).message_);
    }

    #[inline]
    pub unsafe fn v8_crdtp_ctor_DispatchResponse_ref_c1dd8(this: *mut Self, p1: *mut Self) {
        (*this).code_ = (*p1).code_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message_, &raw mut (*p1).message_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).code_ = (*p1).code_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).message_, &raw mut (*p1).message_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message_); }

    #[inline]
    pub unsafe fn Message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).message_ }

    #[inline]
    pub unsafe fn Code(this: *const Self) -> DispatchCode { (*this).code_ }

    #[inline]
    pub unsafe fn IsSuccess(this: *const Self) -> bool { (*this).code_ == dispatch_code::SUCCESS }

    #[inline]
    pub unsafe fn IsFallThrough(this: *const Self) -> bool { (*this).code_ == dispatch_code::FALL_THROUGH }

    #[inline]
    pub unsafe fn IsError(this: *const Self) -> bool { (*this).code_ < dispatch_code::SUCCESS }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).message_); }
}

// =============================================================================
// Dispatchable - a shallow parser for CBOR encoded DevTools messages
// =============================================================================

/// This parser extracts only the known top-level fields from a CBOR encoded map;
/// method, id, sessionId, and params.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatchable {
    pub serialized_: __Cr_span_af3c9<u8, *const u8>,
    pub status_: Status,
    pub has_call_id_: bool,
    pub call_id_: i32,
    pub method_: __Cr_span_af3c9<u8, *const u8>,
    pub params_seen_: bool,
    pub params_: __Cr_span_af3c9<u8, *const u8>,
    pub session_id_: __Cr_span_af3c9<u8, *const u8>,
    pub associated_data_: basic_string_view<i8, char_traits_i8>,
    pub fallthrough_callback_: __Cr_function_fn_90cbb,
}

impl rt::Destroy for Dispatchable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Dispatchable) { Dispatchable::dtor(this) }
}

impl Dispatchable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_90cbb::__Cr_dtor_1049c(&raw mut (*this).fallthrough_callback_);
    }

    /// The serialized message that we just parsed.
    #[inline]
    pub unsafe fn Serialized(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> { (*this).serialized_ }

    /// Top level field: the command to be executed, fully qualified by
    /// domain. E.g. "Page.createIsolatedWorld".
    #[inline]
    pub unsafe fn Method(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> { (*this).method_ }

    /// Used to identify protocol connections attached to a specific
    /// target. See Target.attachToTarget, Target.setAutoAttach.
    #[inline]
    pub unsafe fn SessionId(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> { (*this).session_id_ }

    /// The call id, a sequence number that's used in responses to indicate
    /// the request to which the response belongs.
    #[inline]
    pub unsafe fn CallId(this: *const Self) -> i32 { (*this).call_id_ }

    #[inline]
    pub unsafe fn HasCallId(this: *const Self) -> bool { (*this).has_call_id_ }

    /// The payload of the request in CBOR format. The |Dispatchable| parser does
    /// not parse into this; it only provides access to its raw contents here.
    #[inline]
    pub unsafe fn Params(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> { (*this).params_ }

    #[inline]
    pub unsafe fn AssociatedData(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        (*this).associated_data_
    }
}

// =============================================================================
// DomainDispatcher - Dispatching betwen protocol methods within a domain.
// =============================================================================

/// This class is subclassed by |DomainDispatcherImpl|, which we generate per
/// DevTools domain. It contains routines called from the generated code,
/// e.g. ::MaybeReportInvalidParams, which are optimized for small code size.
/// The most important method is ::Dispatch, which implements method dispatch
/// by command name lookup.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcher_vtable {
    pub destroy: unsafe fn(*mut DomainDispatcher),
    pub delete: unsafe fn(*mut DomainDispatcher),
    pub Dispatch: unsafe fn(*mut DomainDispatcher, __Cr_span_af3c9<u8, *const u8>, *mut Dispatchable) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcher {
    pub vptr: *const rt::Table,
    pub frontend_channel_: *mut FrontendChannel,
    pub weak_ptrs_: unordered_set_WeakPtr_ptr,
}

pub static DomainDispatcher_VTABLE: rt::Const<(rt::VTable<DomainDispatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DomainDispatcher_vtable {
        destroy: DomainDispatcher::dtor,
        delete: |p0| unsafe {
            DomainDispatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Dispatch: |p0, p1, p2| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcher_WeakPtr {
    pub dispatcher_: *mut DomainDispatcher,
}

impl DomainDispatcher_WeakPtr {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut DomainDispatcher { (*this).dispatcher_ }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) { (*this).dispatcher_ = std::ptr::null_mut::<DomainDispatcher>(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcher_Callback_vtable {
    pub destroy: unsafe fn(*mut DomainDispatcher_Callback),
    pub delete: unsafe fn(*mut DomainDispatcher_Callback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcher_Callback {
    pub vptr: *const rt::Table,
    pub backend_impl_: unique_ptr_WeakPtr,
    pub call_id_: i32,
    /// Subclasses of this class are instantiated from generated code which
    /// passes a string literal for the method name to the constructor. So the
    /// storage for |method| is the binary of the running process.
    pub method_: __Cr_span_af3c9<u8, *const u8>,
    pub message_: vector_JsType,
    pub fallthrough_callback_: __Cr_function_fn_90cbb,
}

pub static DomainDispatcher_Callback_VTABLE: rt::Const<(rt::VTable<DomainDispatcher_Callback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainDispatcher_Callback_vtable {
            destroy: DomainDispatcher_Callback::dtor,
            delete: |p0| unsafe {
                DomainDispatcher_Callback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

/// =============================================================================
/// UberDispatcher - dispatches between domains (backends).
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcher_vtable {
    pub destroy: unsafe fn(*mut UberDispatcher),
    pub delete: unsafe fn(*mut UberDispatcher),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcher {
    pub vptr: *const rt::Table,
    pub frontend_channel_: *mut FrontendChannel,
    /// Pairs of ascii strings of the form ("Domain1.method1","Domain2.method2")
    /// indicating that the first element of each pair redirects to the second.
    /// Sorted by first element.
    pub redirects_: vector_pair_span_const_u8_span_const_u8,
    /// Domain dispatcher instances, sorted by their domain name.
    pub dispatchers_: vector_3d19,
}

impl rt::Destroy for UberDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UberDispatcher) { UberDispatcher::dtor(this) }
}

pub static UberDispatcher_VTABLE: rt::Const<(rt::VTable<UberDispatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UberDispatcher_vtable {
        destroy: UberDispatcher::dtor,
        delete: |p0| unsafe {
            UberDispatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl UberDispatcher {
    /// Invoked from generated code for wiring domain backends; that is,
    /// connecting domain handlers to an uber dispatcher.
    /// See <domain-namespace>::Dispatcher::Wire(UberDispatcher*,Backend*).
    #[inline]
    pub unsafe fn channel(this: *const Self) -> *mut FrontendChannel { (*this).frontend_channel_ }
}
