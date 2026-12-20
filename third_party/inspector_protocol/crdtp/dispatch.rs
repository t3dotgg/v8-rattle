// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/dispatch.cc, third_party/inspector_protocol/crdtp/dispatch.h

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::algorithm::inplace_merge;
use crate::lib::functional::{function_28, swap};
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    Delete, NewWithData, NewWithIsolateAndToken, allocator, default_delete, make_unique_with_args_move,
    make_unique_with_args_ref, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{add_str, add_str_string, memchr, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetWeakPtr;
use crate::lib::utility::{PairU8SpanDomainDispatcher, PairU8SpanU8, make_pair_move, pair};
use crate::lib::vector::vector;
use crate::src::copies::lib::memory::make_unique_weak_ptr;
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, check_cbor_message, new_cbor_encoder,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::{find_by_first, find_by_first_with_default_value_u8};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerState;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{
    make_span, span_equals, span_from, span_from_string, span_from_vector, span_less_than,
};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};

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
    pub code: DispatchCode,
    /// For error responses, a message describing the error.
    /// For fall-through responses, fall-through associated message.
    pub message: string,
}

impl DispatchResponse {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { code: (*other).code, message: string::new_copy(&raw const (*other).message) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { code: (*other).code, message: string::new_move(&raw mut (*other).message) }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).code = (*other).code;
        string::assign_move(&raw mut (*this).message, &raw mut (*other).message);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).message); }
}

rt::forward!(DispatchResponse as NewWithZone<*mut DispatchResponse, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);

impl DispatchResponse {
    #[inline]
    pub unsafe fn message(this: *const Self) -> *const string { &raw const (*this).message }

    #[inline]
    pub unsafe fn code(this: *const Self) -> DispatchCode { (*this).code }

    #[inline]
    pub unsafe fn is_success(this: *const Self) -> bool { (*this).code == dispatch_code::SUCCESS }

    #[inline]
    pub unsafe fn is_fall_through(this: *const Self) -> bool { (*this).code == dispatch_code::FALL_THROUGH }

    #[inline]
    pub unsafe fn is_error(this: *const Self) -> bool { (*this).code < dispatch_code::SUCCESS }

    #[inline]
    pub unsafe fn new() -> Self { Self { code: 0, message: string::new() } }
}

impl rt::Destroy for DispatchResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut DispatchResponse) { DispatchResponse::destroy(this) }
}

// =============================================================================
// Dispatchable - a shallow parser for CBOR encoded DevTools messages
// =============================================================================

/// This parser extracts only the known top-level fields from a CBOR encoded map;
/// method, id, sessionId, and params.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatchable {
    pub serialized: span<u8, *const u8>,
    pub status: Status,
    pub has_call_id: bool,
    pub call_id: i32,
    pub method: span<u8, *const u8>,
    pub params_seen: bool,
    pub params: span<u8, *const u8>,
    pub session_id: span<u8, *const u8>,
    pub associated_data: string_view,
    pub fallthrough_callback: function_28,
}

impl Dispatchable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { function_28::destroy(&raw mut (*this).fallthrough_callback); }

    /// The serialized message that we just parsed.
    #[inline]
    pub unsafe fn serialized(this: *const Self) -> span<u8, *const u8> { (*this).serialized }

    /// Top level field: the command to be executed, fully qualified by
    /// domain. E.g. "Page.createIsolatedWorld".
    #[inline]
    pub unsafe fn method(this: *const Self) -> span<u8, *const u8> { (*this).method }

    /// Used to identify protocol connections attached to a specific
    /// target. See Target.attachToTarget, Target.setAutoAttach.
    #[inline]
    pub unsafe fn session_id(this: *const Self) -> span<u8, *const u8> { (*this).session_id }

    /// The call id, a sequence number that's used in responses to indicate
    /// the request to which the response belongs.
    #[inline]
    pub unsafe fn call_id(this: *const Self) -> i32 { (*this).call_id }

    #[inline]
    pub unsafe fn has_call_id(this: *const Self) -> bool { (*this).has_call_id }

    /// The payload of the request in CBOR format. The |Dispatchable| parser does
    /// not parse into this; it only provides access to its raw contents here.
    #[inline]
    pub unsafe fn params(this: *const Self) -> span<u8, *const u8> { (*this).params }

    #[inline]
    pub unsafe fn associated_data(this: *const Self) -> string_view { (*this).associated_data }
}

impl rt::Destroy for Dispatchable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Dispatchable) { Dispatchable::destroy(this) }
}

// =============================================================================
// DomainDispatcher - Dispatching betwen protocol methods within a domain.
// =============================================================================

/// This class is subclassed by |DomainDispatcherImpl|, which we generate per
/// DevTools domain. It contains routines called from the generated code,
/// e.g. ::MaybeReportInvalidParams, which are optimized for small code size.
/// The most important method is ::dispatch, which implements method dispatch
/// by command name lookup.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcher {
    pub vptr: *const rt::Table,
    pub frontend_channel: *mut FrontendChannel,
    pub weak_ptrs: UnorderedSetWeakPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakPtr {
    pub dispatcher: *mut DomainDispatcher,
}

impl WeakPtr {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut DomainDispatcher { (*this).dispatcher }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) { (*this).dispatcher = std::ptr::null_mut::<DomainDispatcher>(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherCallback {
    pub vptr: *const rt::Table,
    pub backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
    pub call_id: i32,
    /// Subclasses of this class are instantiated from generated code which
    /// passes a string literal for the method name to the constructor. So the
    /// storage for |method| is the binary of the running process.
    pub method: span<u8, *const u8>,
    pub message: vector<u8, allocator<u8>>,
    pub fallthrough_callback: function_28,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherCallbackVtable {
    pub destroy: unsafe fn(*mut DomainDispatcherCallback),
    pub delete: unsafe fn(*mut DomainDispatcherCallback),
}

pub static DOMAIN_DISPATCHER_CALLBACK_VTABLE: rt::Const<(rt::VTable<DomainDispatcherCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: DomainDispatcherCallback::destroy,
            delete: |p0| unsafe {
                DomainDispatcherCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl DomainDispatcher {
    /// Given a |command_name| without domain qualification, looks up the
    /// corresponding method and attempeds to parse and execute it.
    /// If the command is not found, returns false. Otherwise and possible
    /// result, whether a response or error, is send using underlying
    /// frontend_channel.
    #[inline(always)]
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        ((**(this as *const *const DomainDispatcherVtable)).dispatch)(this, command_name, dispatchable)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherVtable {
    pub destroy: unsafe fn(*mut DomainDispatcher),
    pub delete: unsafe fn(*mut DomainDispatcher),
    pub dispatch: unsafe fn(*mut DomainDispatcher, span<u8, *const u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_VTABLE: rt::Const<(rt::VTable<DomainDispatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DomainDispatcherVtable {
        destroy: DomainDispatcher::destroy,
        delete: |p0| unsafe {
            DomainDispatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        dispatch: |p0, p1, p2| rt::pure_virtual(),
    },
},));

/// =============================================================================
/// UberDispatcher - dispatches between domains (backends).
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcher {
    pub vptr: *const rt::Table,
    pub frontend_channel: *mut FrontendChannel,
    /// Pairs of ascii strings of the form ("Domain1.method1","Domain2.method2")
    /// indicating that the first element of each pair redirects to the second.
    /// Sorted by first element.
    pub redirects: vector<PairU8SpanU8, allocator<PairU8SpanU8>>,
    /// Domain dispatcher instances, sorted by their domain name.
    pub dispatchers: vector<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>,
}

impl UberDispatcher {
    /// Invoked from generated code for wiring domain backends; that is,
    /// connecting domain handlers to an uber dispatcher.
    /// See <domain-namespace>::Dispatcher::Wire(UberDispatcher*,Backend*).
    #[inline]
    pub unsafe fn channel(this: *const Self) -> *mut FrontendChannel { (*this).frontend_channel }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherVtable {
    pub destroy: unsafe fn(*mut UberDispatcher),
    pub delete: unsafe fn(*mut UberDispatcher),
}

impl rt::Destroy for UberDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UberDispatcher) { UberDispatcher::destroy(this) }
}

pub static UBER_DISPATCHER_VTABLE: rt::Const<(rt::VTable<UberDispatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UberDispatcherVtable {
        destroy: UberDispatcher::destroy,
        delete: |p0| unsafe {
            UberDispatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl DispatchResponse {
    // =============================================================================
    // DispatchResponse - Error status and chaining / fall through
    // =============================================================================

    pub unsafe fn success(ret: *mut Self) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::SUCCESS;
        core::mem::forget(_result);
    }

    pub unsafe fn fall_through(ret: *mut Self) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::FALL_THROUGH;
        core::mem::forget(_result);
    }

    pub unsafe fn fall_through_with_associated_data(ret: *mut Self, associated_data: *mut string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::FALL_THROUGH;
        string::assign_move(&raw mut (*ret).message, associated_data);
        core::mem::forget(_result);
    }

    /// Indicates that a message could not be parsed. E.g., malformed JSON.
    pub unsafe fn parse_error(ret: *mut Self, message: *mut string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::PARSE_ERROR;
        string::assign_move(&raw mut (*ret).message, message);
        core::mem::forget(_result);
    }

    /// Indicates that a request is lacking required top-level properties
    /// ('id', 'method'), has top-level properties of the wrong type, or has
    /// unknown top-level properties.
    pub unsafe fn invalid_request(ret: *mut Self, message: *mut string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::INVALID_REQUEST;
        string::assign_move(&raw mut (*ret).message, message);
        core::mem::forget(_result);
    }

    /// Indicates that a protocol method such as "Page.bringToFront" could not be
    /// dispatched because it's not known to the (domain) dispatcher.
    pub unsafe fn method_not_found(ret: *mut Self, message: *mut string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::METHOD_NOT_FOUND;
        string::assign_move(&raw mut (*ret).message, message);
        core::mem::forget(_result);
    }

    /// Indicates that the params sent to a domain handler are invalid.
    pub unsafe fn invalid_params(ret: *mut Self, message: *mut string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::INVALID_PARAMS;
        string::assign_move(&raw mut (*ret).message, message);
        core::mem::forget(_result);
    }

    /// Used for application level errors, e.g. within protocol agents.
    pub unsafe fn internal_error(ret: *mut Self) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::INTERNAL_ERROR;
        string::assign_str_2(&raw mut (*ret).message, c"Internal error".as_ptr());
        core::mem::forget(_result);
    }

    /// Used for application level errors, e.g. within protocol agents.
    pub unsafe fn server_error(ret: *mut Self, message: *mut string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::SERVER_ERROR;
        string::assign_move(&raw mut (*ret).message, message);
        core::mem::forget(_result);
    }

    /// Indicate that session with the id specified in the protocol message
    /// was not found (e.g. because it has already been detached).
    pub unsafe fn session_not_found(ret: *mut Self, message: *mut string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).code = dispatch_code::SESSION_NOT_FOUND;
        string::assign_move(&raw mut (*ret).message, message);
        core::mem::forget(_result);
    }
}

impl Dispatchable {
    /// This constructor parses the |serialized| message. If successful,
    /// |ok()| will yield |true|, and |Method()|, |session_id()|, |call_id()|,
    /// |Params()| can be used to access, the extracted contents. Otherwise,
    /// |ok()| will yield |false|, and |dispatch_error()| can be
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
    pub unsafe fn construct(
        this: *mut Self,
        serialized: span<u8, *const u8>,
        associated_data: string_view,
        fallthrough_callback: *mut function_28,
    ) {
        (*this).serialized = serialized;
        (*this).status = Status::new();
        (*this).has_call_id = false;
        (*this).method = span::<u8, *const u8>::new();
        (*this).params_seen = false;
        (*this).params = span::<u8, *const u8>::new();
        (*this).session_id = span::<u8, *const u8>::new();
        (*this).associated_data = associated_data;
        (*this).fallthrough_callback = function_28::new_move(fallthrough_callback);
        let s = check_cbor_message(serialized);
        if !s.ok() {
            (*this).status = Status::with_error(Error::MESSAGE_MUST_BE_AN_OBJECT, s.pos);
            return;
        }
        rt::object!(tokenizer = CBORTokenizer::construct(serialized));
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE) {
            (*this).status = CBORTokenizer::status(tokenizer);
            return;
        }
        // We checked for the envelope start byte above, so the tokenizer
        // must agree here, since it's not an error.
        // Before we enter the envelope, we save the position that we
        // expect to see after we're done parsing the envelope contents.
        // This way we can compare and produce an error if the contents
        // didn't fit exactly into the envelope length.
        let pos_past_envelope = CBORTokenizer::status(tokenizer)
            .pos
            .wrapping_add((*CBORTokenizer::get_envelope_header(tokenizer)).outer_size());
        CBORTokenizer::enter_envelope(tokenizer);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ERROR_VALUE) {
            (*this).status = CBORTokenizer::status(tokenizer);
            return;
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::MAP_START) {
            (*this).status = Status::with_error(Error::MESSAGE_MUST_BE_AN_OBJECT, CBORTokenizer::status(tokenizer).pos);
            return;
        }
        CBORTokenizer::next(tokenizer); // Now we should be pointed at the map key.
        while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            match CBORTokenizer::token_tag(tokenizer) {
                CBORTokenTag::DONE => {
                    (*this).status =
                        Status::with_error(Error::CBOR_UNEXPECTED_EOF_IN_MAP, CBORTokenizer::status(tokenizer).pos);
                    return;
                }
                CBORTokenTag::ERROR_VALUE => {
                    (*this).status = CBORTokenizer::status(tokenizer);
                    return;
                }
                CBORTokenTag::STRING8 => {
                    if !Self::maybe_parse_property(this, tokenizer) {
                        return;
                    }
                }
                _ => {
                    // We require the top-level keys to be UTF8 (US-ASCII in practice).
                    (*this).status =
                        Status::with_error(Error::CBOR_INVALID_MAP_KEY, CBORTokenizer::status(tokenizer).pos);
                    return;
                }
            }
        }
        CBORTokenizer::next(tokenizer);
        if !(*this).has_call_id {
            (*this).status =
                Status::with_error(Error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY, CBORTokenizer::status(tokenizer).pos);
            return;
        }
        if (*this).method.empty() {
            (*this).status = Status::with_error(
                Error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY,
                CBORTokenizer::status(tokenizer).pos,
            );
            return;
        }
        // The contents of the envelope parsed OK, now check that we're at
        // the expected position.
        if pos_past_envelope != CBORTokenizer::status(tokenizer).pos {
            (*this).status =
                Status::with_error(Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, CBORTokenizer::status(tokenizer).pos);
            return;
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::DONE) {
            (*this).status = Status::with_error(Error::CBOR_TRAILING_JUNK, CBORTokenizer::status(tokenizer).pos);
        }
    }

    /// Yields true if parsing was successful. This is cheaper than calling
    /// ::dispatch_error().
    pub unsafe fn ok(this: *const Self) -> bool { (*this).status.ok() }

    /// If !ok(), returns a DispatchResponse with appropriate code and error
    /// which can be sent to the client as a response or notification.
    pub unsafe fn dispatch_error(ret: *mut DispatchResponse, this: *const Self) {
        // TODO(johannes): Replace with DCHECK / similar?
        if (*this).status.ok() {
            DispatchResponse::success(ret);
            return;
        }
        if (*this).status.is_message_error() {
            {
                rt::temp!(t, string);
                Status::message(t.p(), &raw const (*this).status);
                DispatchResponse::invalid_request(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, string);
            Status::to_ascii_string(t.p(), &raw const (*this).status);
            DispatchResponse::parse_error(ret, t.live());
        }
    }

    pub unsafe fn maybe_parse_property(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        let property_name = CBORTokenizer::get_string8(tokenizer);
        if span_equals(span_from(c"id".as_ptr()), property_name) {
            return Self::maybe_parse_call_id(this, tokenizer);
        }
        if span_equals(span_from(c"method".as_ptr()), property_name) {
            return Self::maybe_parse_method(this, tokenizer);
        }
        if span_equals(span_from(c"params".as_ptr()), property_name) {
            return Self::maybe_parse_params(this, tokenizer);
        }
        if span_equals(span_from(c"sessionId".as_ptr()), property_name) {
            return Self::maybe_parse_session_id(this, tokenizer);
        }
        (*this).status = Status::with_error(Error::MESSAGE_HAS_UNKNOWN_PROPERTY, CBORTokenizer::status(tokenizer).pos);
        false
    }

    pub unsafe fn maybe_parse_call_id(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if (*this).has_call_id {
            (*this).status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::status(tokenizer).pos);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::INT32) {
            (*this).status =
                Status::with_error(Error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY, CBORTokenizer::status(tokenizer).pos);
            return false;
        }
        (*this).call_id = CBORTokenizer::get_int32(tokenizer);
        (*this).has_call_id = true;
        CBORTokenizer::next(tokenizer);
        true
    }

    pub unsafe fn maybe_parse_method(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if !(*this).method.empty() {
            (*this).status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::status(tokenizer).pos);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8) {
            (*this).status = Status::with_error(
                Error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY,
                CBORTokenizer::status(tokenizer).pos,
            );
            return false;
        }
        (*this).method = CBORTokenizer::get_string8(tokenizer);
        CBORTokenizer::next(tokenizer);
        true
    }

    pub unsafe fn maybe_parse_params(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if (*this).params_seen {
            (*this).status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::status(tokenizer).pos);
            return false;
        }
        (*this).params_seen = true;
        CBORTokenizer::next(tokenizer);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::NULL_VALUE) {
            CBORTokenizer::next(tokenizer);
            return true;
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
            (*this).status = Status::with_error(
                Error::MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY,
                CBORTokenizer::status(tokenizer).pos,
            );
            return false;
        }
        (*this).params = CBORTokenizer::get_envelope(tokenizer);
        CBORTokenizer::next(tokenizer);
        true
    }

    pub unsafe fn maybe_parse_session_id(this: *mut Self, tokenizer: *mut CBORTokenizer) -> bool {
        if !(*this).session_id.empty() {
            (*this).status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, CBORTokenizer::status(tokenizer).pos);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8) {
            (*this).status = Status::with_error(
                Error::MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY,
                CBORTokenizer::status(tokenizer).pos,
            );
            return false;
        }
        (*this).session_id = CBORTokenizer::get_string8(tokenizer);
        CBORTokenizer::next(tokenizer);
        true
    }

    /// Takes the fallthrough callback, if any.
    pub unsafe fn take_fallthrough_callback(ret: *mut function_28, this: *mut Self) {
        *ret = function_28::new();
        let _result = rt::guard(ret);
        swap::<function_28>(ret, &raw mut (*this).fallthrough_callback);
        core::mem::forget(_result);
    }

    /// Takes the fallthrough callback and dispatches it with stored
    /// call/method/message. The associated_data is passed through to
    /// the other handling layer (not to be confused with the member
    /// associated_data which is the one to be passed to handlers
    /// during current dispatch).
    pub unsafe fn dispatch_fall_through(this: *mut Self, associated_data: *const string) {
        {
            rt::temp!(t, function_28);
            Self::take_fallthrough_callback(t.p(), this);
            function_28::call(
                t.live(),
                (*this).call_id,
                (*this).method,
                (*this).serialized,
                string::to_string_view(associated_data),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolError {
    pub base: Serializable,
    pub dispatch_response: DispatchResponse,
    pub data: string,
    pub call_id: i32,
    pub has_call_id: bool,
}

impl ProtocolError {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ProtocolErrorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PROTOCOL_ERROR_VTABLE);
        string::destroy(&raw mut (*this).data);
        DispatchResponse::destroy(&raw mut (*this).dispatch_response);
        Serializable::destroy(this as *mut Serializable);
    }
}

rt::forward!(ProtocolError as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ProtocolError {
    #[inline]
    pub unsafe fn new(dispatch_response: *mut DispatchResponse) -> Self {
        let mut this = Self {
            base: Serializable::new(),
            dispatch_response: DispatchResponse::new_move(dispatch_response),
            data: string::new(),
            call_id: 0,
            has_call_id: false,
        };
        this.base.vptr = rt::table!(PROTOCOL_ERROR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut vector<u8, allocator<u8>>) {
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(out, &raw mut status));
        ParserHandler::handle_map_begin(encoder.arrow());
        if (*this).has_call_id {
            ParserHandler::handle_string8(encoder.arrow(), span_from(c"id".as_ptr()));
            ParserHandler::handle_int32(encoder.arrow(), (*this).call_id);
        }
        ParserHandler::handle_string8(encoder.arrow(), span_from(c"error".as_ptr()));
        ParserHandler::handle_map_begin(encoder.arrow());
        ParserHandler::handle_string8(encoder.arrow(), span_from(c"code".as_ptr()));
        ParserHandler::handle_int32(encoder.arrow(), DispatchResponse::code(&raw const (*this).dispatch_response));
        ParserHandler::handle_string8(encoder.arrow(), span_from(c"message".as_ptr()));
        ParserHandler::handle_string8(
            encoder.arrow(),
            span_from_string(DispatchResponse::message(&raw const (*this).dispatch_response)),
        );
        if !string::empty(&raw const (*this).data) {
            ParserHandler::handle_string8(encoder.arrow(), span_from(c"data".as_ptr()));
            ParserHandler::handle_string8(encoder.arrow(), span_from_string(&raw const (*this).data));
        }
        ParserHandler::handle_map_end(encoder.arrow());
        ParserHandler::handle_map_end(encoder.arrow());
    }

    #[inline]
    pub unsafe fn set_call_id(this: *mut Self, call_id: i32) {
        (*this).has_call_id = true;
        (*this).call_id = call_id;
    }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, data: *mut string) { string::assign_move(&raw mut (*this).data, data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolErrorVtable {
    pub append_serialized: unsafe fn(*const ProtocolError, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ProtocolError),
    pub delete: unsafe fn(*mut ProtocolError),
}

pub static PROTOCOL_ERROR_VTABLE: rt::Const<(rt::VTable<ProtocolErrorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolErrorVtable {
        append_serialized: ProtocolError::append_serialized,
        destroy: ProtocolError::destroy,
        delete: |p0| unsafe {
            ProtocolError::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(ProtocolError as NewWithData<DispatchResponse>: new(dispatch_response: *mut DispatchResponse) -> Self = Self::new);

// =============================================================================
// Helpers for creating protocol cresponses and notifications.
// =============================================================================

// The resulting notifications can be sent to a protocol client,
// usually via a FrontendChannel (see frontend_channel.h).

// =============================================================================
// Helpers for creating protocol cresponses and notifications.
// =============================================================================

pub unsafe fn create_error_response(
    call_id: i32,
    dispatch_response: *mut DispatchResponse,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    rt::scoped!(unique_ptr<ProtocolError, default_delete<ProtocolError>>, protocol_error = make_unique_with_args_move::<DispatchResponse, ProtocolError>(dispatch_response));
    ProtocolError::set_call_id(protocol_error.arrow(), call_id);
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr::<
        unique_ptr<ProtocolError, default_delete<ProtocolError>>,
        ProtocolError,
    >(&raw mut protocol_error)
}

pub unsafe fn create_error_response_with_state(
    call_id: i32,
    dispatch_response: *mut DispatchResponse,
    state: *const DeserializerState,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    rt::scoped!(unique_ptr<ProtocolError, default_delete<ProtocolError>>, protocol_error = make_unique_with_args_move::<DispatchResponse, ProtocolError>(dispatch_response));
    ProtocolError::set_call_id(protocol_error.arrow(), call_id);
    // TODO(caseq): should we plumb the call name here?
    {
        rt::temp!(t, string);
        ProtocolError::set_data(protocol_error.arrow(), {
            DeserializerState::error_message(t.p(), state, make_span::<7>(rt::literal(b"params\0")));
            t.live()
        });
    }
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr::<
        unique_ptr<ProtocolError, default_delete<ProtocolError>>,
        ProtocolError,
    >(&raw mut protocol_error)
}

pub unsafe fn create_error_notification(
    dispatch_response: *mut DispatchResponse,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr::<
        unique_ptr<ProtocolError, default_delete<ProtocolError>>,
        ProtocolError,
    >(&mut rt::scoped(make_unique_with_args_move::<DispatchResponse, ProtocolError>(dispatch_response)).0)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response {
    pub base: Serializable,
    pub call_id: i32,
    pub params: unique_ptr<Serializable, default_delete<Serializable>>,
}

impl Response {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ResponseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(RESPONSE_VTABLE);
        unique_ptr::<Serializable, default_delete<Serializable>>::destroy::<(), (), ()>(&raw mut (*this).params);
        Serializable::destroy(this as *mut Serializable);
    }
}

rt::forward!(Response as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Response {
    #[inline]
    pub unsafe fn new(call_id: i32, mut params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self {
        let _params = rt::guard(&raw mut params);
        let mut this = Self {
            base: Serializable::new(),
            call_id,
            params: unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut params),
        };
        this.base.vptr = rt::table!(RESPONSE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut vector<u8, allocator<u8>>) {
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(out, &raw mut status));
        ParserHandler::handle_map_begin(encoder.arrow());
        ParserHandler::handle_string8(encoder.arrow(), span_from(c"id".as_ptr()));
        ParserHandler::handle_int32(encoder.arrow(), (*this).call_id);
        ParserHandler::handle_string8(encoder.arrow(), span_from(c"result".as_ptr()));
        if (*this).params.to_bool() {
            Serializable::append_serialized((*this).params.arrow(), out);
        } else {
            ParserHandler::handle_map_begin(encoder.arrow());
            ParserHandler::handle_map_end(encoder.arrow());
        }
        ParserHandler::handle_map_end(encoder.arrow());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResponseVtable {
    pub append_serialized: unsafe fn(*const Response, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Response),
    pub delete: unsafe fn(*mut Response),
}

pub static RESPONSE_VTABLE: rt::Const<(rt::VTable<ResponseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResponseVtable {
        append_serialized: Response::append_serialized,
        destroy: Response::destroy,
        delete: |p0| unsafe {
            Response::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(Response as NewWithIsolateAndToken<i32, unique_ptr<Serializable, default_delete<Serializable>>>: new(call_id: i32, params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notification {
    pub base: Serializable,
    pub method: *const i8,
    pub params: unique_ptr<Serializable, default_delete<Serializable>>,
}

impl Notification {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NotificationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(NOTIFICATION_VTABLE);
        unique_ptr::<Serializable, default_delete<Serializable>>::destroy::<(), (), ()>(&raw mut (*this).params);
        Serializable::destroy(this as *mut Serializable);
    }
}

rt::forward!(Notification as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Notification {
    #[inline]
    pub unsafe fn new(method: *const i8, mut params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self {
        let _params = rt::guard(&raw mut params);
        let mut this = Self {
            base: Serializable::new(),
            method,
            params: unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut params),
        };
        this.base.vptr = rt::table!(NOTIFICATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut vector<u8, allocator<u8>>) {
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(out, &raw mut status));
        ParserHandler::handle_map_begin(encoder.arrow());
        ParserHandler::handle_string8(encoder.arrow(), span_from(c"method".as_ptr()));
        ParserHandler::handle_string8(encoder.arrow(), span_from((*this).method));
        ParserHandler::handle_string8(encoder.arrow(), span_from(c"params".as_ptr()));
        if (*this).params.to_bool() {
            Serializable::append_serialized((*this).params.arrow(), out);
        } else {
            ParserHandler::handle_map_begin(encoder.arrow());
            ParserHandler::handle_map_end(encoder.arrow());
        }
        ParserHandler::handle_map_end(encoder.arrow());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotificationVtable {
    pub append_serialized: unsafe fn(*const Notification, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Notification),
    pub delete: unsafe fn(*mut Notification),
}

pub static NOTIFICATION_VTABLE: rt::Const<(rt::VTable<NotificationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NotificationVtable {
        append_serialized: Notification::append_serialized,
        destroy: Notification::destroy,
        delete: |p0| unsafe {
            Notification::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(Notification as NewWithIsolateAndToken<*const i8, unique_ptr<Serializable, default_delete<Serializable>>>: new(method: *const i8, params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self = Self::new);

pub unsafe fn create_response(
    call_id: i32,
    mut params: unique_ptr<Serializable, default_delete<Serializable>>,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    let _params = rt::guard(&raw mut params);
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr::<
        unique_ptr<Response, default_delete<Response>>,
        Response,
    >(
        &mut rt::scoped(make_unique_with_args_ref::<
            i32,
            *mut unique_ptr<Serializable, default_delete<Serializable>>,
            Response,
            unique_ptr<Serializable, default_delete<Serializable>>,
        >(call_id, &raw mut params))
        .0,
    )
}

pub unsafe fn create_notification(
    method: *const i8,
    mut params: unique_ptr<Serializable, default_delete<Serializable>>,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    let _params = rt::guard(&raw mut params);
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr::<
        unique_ptr<Notification, default_delete<Notification>>,
        Notification,
    >(
        &mut rt::scoped(make_unique_with_args_ref::<
            *const i8,
            *mut unique_ptr<Serializable, default_delete<Serializable>>,
            Notification,
            unique_ptr<Serializable, default_delete<Serializable>>,
        >(method, &raw mut params))
        .0,
    )
}

impl WeakPtr {
    /// =============================================================================
    /// DomainDispatcher - Dispatching betwen protocol methods within a domain.
    /// =============================================================================
    pub unsafe fn construct(this: *mut Self, dispatcher: *mut DomainDispatcher) { (*this).dispatcher = dispatcher; }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).dispatcher.is_null() {
            UnorderedSetWeakPtr::erase_k(&raw mut (*(*this).dispatcher).weak_ptrs, &{ this });
        }
    }
}

rt::forward!(WeakPtr as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl DomainDispatcherCallback {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(DOMAIN_DISPATCHER_CALLBACK_VTABLE);
        function_28::destroy(&raw mut (*this).fallthrough_callback);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).message);
        unique_ptr::<WeakPtr, default_delete<WeakPtr>>::destroy_2::<()>(&raw mut (*this).backend_impl);
    }

    pub unsafe fn dispose(this: *mut Self) {
        unique_ptr::<WeakPtr, default_delete<WeakPtr>>::assign_mutrtcvoid_mutrtcvoid(
            &raw mut (*this).backend_impl,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    /// |method| must point at static storage (a C++ string literal in practice).
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        (*this).vptr = rt::table!(DOMAIN_DISPATCHER_CALLBACK_VTABLE);
        (*this).backend_impl = unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl);
        (*this).call_id = Dispatchable::call_id(dispatchable);
        (*this).method = Dispatchable::method(dispatchable);
        (*this).message = vector::<u8, allocator<u8>>::with_first_first_2::<__wrap_iter<*const u8>>(
            Dispatchable::serialized(dispatchable).begin(),
            Dispatchable::serialized(dispatchable).end(),
        );
        Dispatchable::take_fallthrough_callback(&raw mut (*this).fallthrough_callback, dispatchable);
    }

    pub unsafe fn send_if_active(
        this: *mut Self,
        mut partial_message: unique_ptr<Serializable, default_delete<Serializable>>,
        response: *const DispatchResponse,
    ) {
        let _partial_message = rt::guard(&raw mut partial_message);
        if !(*this).backend_impl.to_bool() || WeakPtr::get((*this).backend_impl.arrow()).is_null() {
            return;
        }
        DomainDispatcher::send_response(
            WeakPtr::get((*this).backend_impl.arrow()),
            (*this).call_id,
            response,
            unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut partial_message),
        );
        unique_ptr::<WeakPtr, default_delete<WeakPtr>>::assign_mutrtcvoid_mutrtcvoid(
            &raw mut (*this).backend_impl,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    pub unsafe fn fall_through_if_active(this: *mut Self) {
        if !(*this).backend_impl.to_bool() || WeakPtr::get((*this).backend_impl.arrow()).is_null() {
            return;
        }
        // Fallthrough callback may be retaining session which outlives backend.
        // TODO(caseq): handle fall-through associated data for async callbacks.
        function_28::call(
            &raw const (*this).fallthrough_callback,
            (*this).call_id,
            (*this).method,
            span_from_vector::<u8>(&raw const (*this).message),
            string_view::new(),
        );
        function_28::assign(&raw mut (*this).fallthrough_callback, std::ptr::null_mut::<rt::c_void>());
        unique_ptr::<WeakPtr, default_delete<WeakPtr>>::assign_mutrtcvoid_mutrtcvoid(
            &raw mut (*this).backend_impl,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl DomainDispatcher {
    pub unsafe fn construct(this: *mut Self, frontend_channel: *mut FrontendChannel) {
        (*this).vptr = rt::table!(DOMAIN_DISPATCHER_VTABLE);
        (*this).frontend_channel = frontend_channel;
        (*this).weak_ptrs = UnorderedSetWeakPtr::new();
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DomainDispatcherVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(DOMAIN_DISPATCHER_VTABLE);
        Self::clear_frontend(this);
        UnorderedSetWeakPtr::destroy(&raw mut (*this).weak_ptrs);
    }
}

rt::forward!(DomainDispatcher as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DomainDispatcher {
    /// Sends a response to the client via the channel.
    pub unsafe fn send_response(
        this: *mut Self,
        call_id: i32,
        response: *const DispatchResponse,
        mut result: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _result = rt::guard(&raw mut result);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = unique_ptr::<Serializable, default_delete<Serializable>>::new());
        if DispatchResponse::is_error(response) {
            unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                &raw mut serializable,
                &mut rt::scoped(create_error_response(
                    call_id,
                    &mut rt::scoped(DispatchResponse::new_copy(response)).0,
                ))
                .0,
            );
        } else {
            unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                &raw mut serializable,
                &mut rt::scoped(create_response(
                    call_id,
                    unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
                ))
                .0,
            );
        }
        FrontendChannel::send_protocol_response(
            (*this).frontend_channel,
            call_id,
            unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut serializable),
        );
    }

    pub unsafe fn report_invalid_params(
        this: *mut Self,
        dispatchable: *const Dispatchable,
        state: *const DeserializerState,
    ) {
        if !(*this).frontend_channel.is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                FrontendChannel::send_protocol_response(
                    (*this).frontend_channel,
                    Dispatchable::call_id(dispatchable),
                    create_error_response_with_state(
                        Dispatchable::call_id(dispatchable),
                        {
                            DispatchResponse::invalid_params(t_2.p(), {
                                *t.p() = string::with_s(c"Invalid parameters".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                        state,
                    ),
                );
            }
        }
    }

    pub unsafe fn clear_frontend(this: *mut Self) {
        (*this).frontend_channel = std::ptr::null_mut::<FrontendChannel>();
        let mut begin = UnorderedSetWeakPtr::begin_mut(&raw mut (*this).weak_ptrs);
        let end = UnorderedSetWeakPtr::end_mut(&raw mut (*this).weak_ptrs);
        while ne_hash_const_iterator::<*mut WeakPtr, *mut WeakPtr>(begin, end) {
            let weak = begin.deref();
            WeakPtr::dispose(*weak);
            __hash_const_iterator::<*mut __hash_node<*mut WeakPtr, *mut WeakPtr>>::inc(&raw mut begin);
        }
        UnorderedSetWeakPtr::clear_2(&raw mut (*this).weak_ptrs);
    }

    pub unsafe fn weak_ptr(this: *mut Self) -> unique_ptr<WeakPtr, default_delete<WeakPtr>> {
        let mut weak = make_unique_weak_ptr(this);
        let _weak = rt::guard(&raw mut weak);
        UnorderedSetWeakPtr::insert(&raw mut (*this).weak_ptrs, &mut weak.get());
        core::mem::forget(_weak);
        weak
    }
}

impl UberDispatcher {
    /// |frontend_hannel| can't be nullptr.
    /// =============================================================================
    /// UberDispatcher - dispatches between domains (backends).
    /// =============================================================================
    pub unsafe fn construct(this: *mut Self, frontend_channel: *mut FrontendChannel) {
        (*this).vptr = rt::table!(UBER_DISPATCHER_VTABLE);
        (*this).frontend_channel = frontend_channel;
        (*this).redirects = vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::new();
        (*this).dispatchers = vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(UBER_DISPATCHER_VTABLE);
        vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::destroy_2(
            &raw mut (*this).dispatchers,
        );
        vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::destroy(&raw mut (*this).redirects);
    }
}

pub const NOT_FOUND: usize = usize::MAX;

pub unsafe fn dot_idx(method: span<u8, *const u8>) -> usize {
    let p = memchr(method.data() as *const rt::c_void, b'.' as i32, method.size());
    if !p.is_null() { rt::ptr_diff(p as *const u8, method.data()) as usize } else { NOT_FOUND }
}

impl UberDispatcher {
    /// Dispatches the provided |dispatchable| considering all redirects and domain
    /// handlers registered with this uber dispatcher. Also see |DispatchResult|.
    /// |dispatchable.ok()| must hold - callers must check this separately and
    /// deal with errors.
    pub unsafe fn dispatch(this: *mut Self, dispatchable: *mut Dispatchable) {
        let method = find_by_first_with_default_value_u8(
            &raw const (*this).redirects,
            Dispatchable::method(dispatchable),
            /* default_value= */ Dispatchable::method(dispatchable),
        );
        let dot_idx = self::dot_idx(method);
        if dot_idx != NOT_FOUND {
            let domain = method.subspan(0, dot_idx);
            let command = method.subspan(dot_idx + 1, DYNAMIC_EXTENT);
            let dispatcher = find_by_first(&raw const (*this).dispatchers, domain);
            if !dispatcher.is_null() {
                if DomainDispatcher::dispatch(dispatcher, command, dispatchable) {
                    return;
                }
            }
        }
        {
            rt::object!(function_28, fallthrough = Dispatchable::take_fallthrough_callback(dispatchable));
            if function_28::to_bool(fallthrough) {
                function_28::call(
                    fallthrough,
                    Dispatchable::call_id(dispatchable),
                    Dispatchable::method(dispatchable),
                    Dispatchable::serialized(dispatchable),
                    string_view::new(),
                );
            } else {
                Self::send_method_not_found(this, Dispatchable::call_id(dispatchable), method);
            }
        }
    }

    pub unsafe fn send_method_not_found(this: *mut Self, call_id: i32, method: span<u8, *const u8>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, DispatchResponse);
            FrontendChannel::send_protocol_response(
                (*this).frontend_channel,
                call_id,
                create_error_response(call_id, {
                    DispatchResponse::method_not_found(t_4.p(), {
                        add_str_string(
                            t_2.p(),
                            {
                                add_str(t_3.p(), c"'".as_ptr(), {
                                    *t.p() = string::with_first::<__wrap_iter<*const u8>, ()>(
                                        method.begin(),
                                        method.end(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                });
                                t_3.live()
                            },
                            c"' wasn't found".as_ptr(),
                        );
                        t_2.live()
                    });
                    t_4.live()
                }),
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

impl<T: Copy> FirstLessThan<T> {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        left: *const pair<span<u8, *const u8>, T>,
        right: *const pair<span<u8, *const u8>, T>,
    ) -> bool {
        span_less_than((*left).first, (*right).first)
    }
}

impl UberDispatcher {
    /// Invoked from generated code for wiring domain backends; that is,
    /// connecting domain handlers to an uber dispatcher.
    /// See <domain-namespace>::Dispatcher::Wire(UberDispatcher*,Backend*).
    pub unsafe fn wire_backend(
        this: *mut Self,
        domain: span<u8, *const u8>,
        sorted_redirects: *const vector<PairU8SpanU8, allocator<PairU8SpanU8>>,
        mut dispatcher: unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>,
    ) {
        let _dispatcher = rt::guard(&raw mut dispatcher);
        let it = vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::insert_copy_with_last_u8_span(
            &raw mut (*this).redirects,
            __wrap_iter::<*const PairU8SpanU8>::from_ptr(vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::end_mut(
                &raw mut (*this).redirects,
            )),
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::begin(sorted_redirects),
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::end(sorted_redirects),
        );
        inplace_merge::<span<u8, *const u8>>(
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::begin_mut(&raw mut (*this).redirects),
            it,
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::end_mut(&raw mut (*this).redirects),
            rt::zeroed!(FirstLessThan<span<u8, *const u8>>),
        );
        let jt = vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::insert_u8(
            &raw mut (*this).dispatchers,
            __wrap_iter::<*const PairU8SpanDomainDispatcher>::from_ptr(vector::<
                PairU8SpanDomainDispatcher,
                allocator<PairU8SpanDomainDispatcher>,
            >::end_mut(
                &raw mut (*this).dispatchers
            )),
            &mut rt::scoped(make_pair_move::<
                span<u8, *const u8>,
                unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>,
            >(domain, &raw mut dispatcher))
            .0,
        );
        inplace_merge::<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>(
            vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::begin_mut(
                &raw mut (*this).dispatchers,
            ),
            jt,
            vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::end_mut(
                &raw mut (*this).dispatchers,
            ),
            rt::zeroed!(FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>),
        );
    }
}
