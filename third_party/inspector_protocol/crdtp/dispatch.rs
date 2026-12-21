// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/dispatch.cc, third_party/inspector_protocol/crdtp/dispatch.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::inplace_merge;
use crate::lib::functional::function_28;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::{WrapIterU8Span, __wrap_iter};
use crate::lib::memory::{
    NewWithData, NewWithIsolateAndToken, allocator, default_delete, make_unique_with_args_3, make_unique_with_args_ref,
    unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{add_str, add_string, memchr, string};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetWeakPtr;
use crate::lib::utility::{PairU8SpanDomainDispatcher, make_pair, pair};
use crate::lib::vector::{VectorU8PairU8, vector};
use crate::src::copies::lib::functional::swap_i32;
use crate::src::copies::lib::memory::make_unique_weak_ptr;
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, check_cbor_message, new_cbor_encoder,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::{find_by_first, find_by_first_with_default_value};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerState;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{
    make_span, span_equals, span_from, span_from_string, span_from_vector, span_less_than,
};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { code: other.code, message: string::new_copy(other.message.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { code: other.code, message: string::new_move(other.message.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().code = other.code;
        self.message.assign_move(other.message.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }
}

rt::forward!(DispatchResponse as NewWithZone<Ptr<DispatchResponse>, false, (), (), (), false>: new(other: Ptr<DispatchResponse>) -> Self = Self::new_move);

impl DispatchResponse {
    #[inline]
    pub unsafe fn message(&self) -> Ptr<string> { self.message.p() }

    #[inline]
    pub unsafe fn code(&self) -> DispatchCode { self.code }

    #[inline]
    pub unsafe fn is_success(&self) -> bool { self.code == dispatch_code::SUCCESS }

    #[inline]
    pub unsafe fn is_fall_through(&self) -> bool { self.code == dispatch_code::FALL_THROUGH }

    #[inline]
    pub unsafe fn is_error(&self) -> bool { self.code < dispatch_code::SUCCESS }

    #[inline]
    pub unsafe fn new() -> Self { Self { code: 0, message: string::new() } }
}

impl rt::Destroy for DispatchResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut DispatchResponse) { DispatchResponse::destroy(&*this) }
}

// =============================================================================
// Dispatchable - a shallow parser for CBOR encoded DevTools messages
// =============================================================================

/// This parser extracts only the known top-level fields from a CBOR encoded map;
/// method, id, sessionId, and params.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatchable {
    pub serialized: span<u8>,
    pub status: Status,
    pub has_call_id: bool,
    pub call_id: i32,
    pub method: span<u8>,
    pub params_seen: bool,
    pub params: span<u8>,
    pub session_id: span<u8>,
    pub associated_data: string_view,
    pub fallthrough_callback: function_28,
}

impl Dispatchable {
    #[inline]
    pub unsafe fn destroy(&self) { self.fallthrough_callback.destroy(); }

    /// The serialized message that we just parsed.
    #[inline]
    pub unsafe fn serialized(&self) -> span<u8> { self.serialized }

    /// Top level field: the command to be executed, fully qualified by
    /// domain. E.g. "Page.createIsolatedWorld".
    #[inline]
    pub unsafe fn method(&self) -> span<u8> { self.method }

    /// Used to identify protocol connections attached to a specific
    /// target. See Target.attachToTarget, Target.setAutoAttach.
    #[inline]
    pub unsafe fn session_id(&self) -> span<u8> { self.session_id }

    /// The call id, a sequence number that's used in responses to indicate
    /// the request to which the response belongs.
    #[inline]
    pub unsafe fn call_id(&self) -> i32 { self.call_id }

    #[inline]
    pub unsafe fn has_call_id(&self) -> bool { self.has_call_id }

    /// The payload of the request in CBOR format. The |Dispatchable| parser does
    /// not parse into this; it only provides access to its raw contents here.
    #[inline]
    pub unsafe fn params(&self) -> span<u8> { self.params }

    #[inline]
    pub unsafe fn associated_data(&self) -> string_view { self.associated_data }
}

impl rt::Destroy for Dispatchable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Dispatchable) { Dispatchable::destroy(&*this) }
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
    pub vptr: Ptr<rt::Table>,
    pub frontend_channel: Ptr<FrontendChannel>,
    pub weak_ptrs: UnorderedSetWeakPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakPtr {
    pub dispatcher: Ptr<DomainDispatcher>,
}

impl WeakPtr {
    #[inline]
    pub unsafe fn get(&self) -> Ptr<DomainDispatcher> { self.dispatcher }

    #[inline]
    pub unsafe fn dispose(&self) { self.m().dispatcher = Ptr::null(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherCallback {
    pub vptr: Ptr<rt::Table>,
    pub backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
    pub call_id: i32,
    /// Subclasses of this class are instantiated from generated code which
    /// passes a string literal for the method name to the constructor. So the
    /// storage for |method| is the binary of the running process.
    pub method: span<u8>,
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
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub unsafe fn dispatch(&self, command_name: span<u8>, dispatchable: Ptr<Dispatchable>) -> bool {
        ((*self.p().cast::<Ptr<DomainDispatcherVtable>>()).dispatch)(self.p().raw(), command_name, dispatchable.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherVtable {
    pub destroy: unsafe fn(*mut DomainDispatcher),
    pub delete: unsafe fn(*mut DomainDispatcher),
    pub dispatch: unsafe fn(*mut DomainDispatcher, span<u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_VTABLE: rt::Const<(rt::VTable<DomainDispatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DomainDispatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub vptr: Ptr<rt::Table>,
    pub frontend_channel: Ptr<FrontendChannel>,
    /// Pairs of ascii strings of the form ("Domain1.method1","Domain2.method2")
    /// indicating that the first element of each pair redirects to the second.
    /// Sorted by first element.
    pub redirects: VectorU8PairU8,
    /// Domain dispatcher instances, sorted by their domain name.
    pub dispatchers: vector<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>,
}

impl UberDispatcher {
    /// Invoked from generated code for wiring domain backends; that is,
    /// connecting domain handlers to an uber dispatcher.
    /// See <domain-namespace>::Dispatcher::Wire(UberDispatcher*,Backend*).
    #[inline]
    pub unsafe fn channel(&self) -> Ptr<FrontendChannel> { self.frontend_channel }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherVtable {
    pub destroy: unsafe fn(*mut UberDispatcher),
    pub delete: unsafe fn(*mut UberDispatcher),
}

impl rt::Destroy for UberDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UberDispatcher) { UberDispatcher::destroy(&*this) }
}

pub static UBER_DISPATCHER_VTABLE: rt::Const<(rt::VTable<UberDispatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UberDispatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl DispatchResponse {
    // =============================================================================
    // DispatchResponse - Error status and chaining / fall through
    // =============================================================================

    pub unsafe fn success(ret: Ptr<Self>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::SUCCESS;
        core::mem::forget(_result);
    }

    pub unsafe fn fall_through(ret: Ptr<Self>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::FALL_THROUGH;
        core::mem::forget(_result);
    }

    pub unsafe fn fall_through_with_associated_data(ret: Ptr<Self>, associated_data: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::FALL_THROUGH;
        ret.message.assign_move(associated_data);
        core::mem::forget(_result);
    }

    /// Indicates that a message could not be parsed. E.g., malformed JSON.
    pub unsafe fn parse_error(ret: Ptr<Self>, message: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::PARSE_ERROR;
        ret.message.assign_move(message);
        core::mem::forget(_result);
    }

    /// Indicates that a request is lacking required top-level properties
    /// ('id', 'method'), has top-level properties of the wrong type, or has
    /// unknown top-level properties.
    pub unsafe fn invalid_request(ret: Ptr<Self>, message: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::INVALID_REQUEST;
        ret.message.assign_move(message);
        core::mem::forget(_result);
    }

    /// Indicates that a protocol method such as "Page.bringToFront" could not be
    /// dispatched because it's not known to the (domain) dispatcher.
    pub unsafe fn method_not_found(ret: Ptr<Self>, message: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::METHOD_NOT_FOUND;
        ret.message.assign_move(message);
        core::mem::forget(_result);
    }

    /// Indicates that the params sent to a domain handler are invalid.
    pub unsafe fn invalid_params(ret: Ptr<Self>, message: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::INVALID_PARAMS;
        ret.message.assign_move(message);
        core::mem::forget(_result);
    }

    /// Used for application level errors, e.g. within protocol agents.
    pub unsafe fn internal_error(ret: Ptr<Self>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::INTERNAL_ERROR;
        ret.message.assign_str_2(c"Internal error".p());
        core::mem::forget(_result);
    }

    /// Used for application level errors, e.g. within protocol agents.
    pub unsafe fn server_error(ret: Ptr<Self>, message: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::SERVER_ERROR;
        ret.message.assign_move(message);
        core::mem::forget(_result);
    }

    /// Indicate that session with the id specified in the protocol message
    /// was not found (e.g. because it has already been detached).
    pub unsafe fn session_not_found(ret: Ptr<Self>, message: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().code = dispatch_code::SESSION_NOT_FOUND;
        ret.message.assign_move(message);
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
        &self,
        serialized: span<u8>,
        associated_data: string_view,
        fallthrough_callback: Ptr<function_28>,
    ) {
        self.m().serialized = serialized;
        self.m().status = Status::new();
        self.m().has_call_id = false;
        self.m().method = span::<u8>::new();
        self.m().params_seen = false;
        self.m().params = span::<u8>::new();
        self.m().session_id = span::<u8>::new();
        self.m().associated_data = associated_data;
        self.m().fallthrough_callback = function_28::new_move(fallthrough_callback);
        let s = check_cbor_message(serialized);
        if !s.ok() {
            self.m().status = Status::with_error(Error::MESSAGE_MUST_BE_AN_OBJECT, s.pos);
            return;
        }
        rt::object!(tokenizer = CBORTokenizer::construct(serialized));
        if matches!(tokenizer.token_tag(), CBORTokenTag::ERROR_VALUE) {
            self.m().status = tokenizer.status();
            return;
        }
        // We checked for the envelope start byte above, so the tokenizer
        // must agree here, since it's not an error.
        // Before we enter the envelope, we save the position that we
        // expect to see after we're done parsing the envelope contents.
        // This way we can compare and produce an error if the contents
        // didn't fit exactly into the envelope length.
        let pos_past_envelope = tokenizer.status().pos.wrapping_add(tokenizer.get_envelope_header().outer_size());
        tokenizer.enter_envelope();
        if matches!(tokenizer.token_tag(), CBORTokenTag::ERROR_VALUE) {
            self.m().status = tokenizer.status();
            return;
        }
        if !matches!(tokenizer.token_tag(), CBORTokenTag::MAP_START) {
            self.m().status = Status::with_error(Error::MESSAGE_MUST_BE_AN_OBJECT, tokenizer.status().pos);
            return;
        }
        tokenizer.next(); // Now we should be pointed at the map key.
        while !matches!(tokenizer.token_tag(), CBORTokenTag::STOP) {
            match tokenizer.token_tag() {
                CBORTokenTag::DONE => {
                    self.m().status = Status::with_error(Error::CBOR_UNEXPECTED_EOF_IN_MAP, tokenizer.status().pos);
                    return;
                }
                CBORTokenTag::ERROR_VALUE => {
                    self.m().status = tokenizer.status();
                    return;
                }
                CBORTokenTag::STRING8 => {
                    if !self.maybe_parse_property(tokenizer) {
                        return;
                    }
                }
                _ => {
                    // We require the top-level keys to be UTF8 (US-ASCII in practice).
                    self.m().status = Status::with_error(Error::CBOR_INVALID_MAP_KEY, tokenizer.status().pos);
                    return;
                }
            }
        }
        tokenizer.next();
        if !self.has_call_id {
            self.m().status = Status::with_error(Error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY, tokenizer.status().pos);
            return;
        }
        if self.method.empty() {
            self.m().status =
                Status::with_error(Error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY, tokenizer.status().pos);
            return;
        }
        // The contents of the envelope parsed OK, now check that we're at
        // the expected position.
        if pos_past_envelope != tokenizer.status().pos {
            self.m().status = Status::with_error(Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, tokenizer.status().pos);
            return;
        }
        if !matches!(tokenizer.token_tag(), CBORTokenTag::DONE) {
            self.m().status = Status::with_error(Error::CBOR_TRAILING_JUNK, tokenizer.status().pos);
        }
    }

    /// Yields true if parsing was successful. This is cheaper than calling
    /// ::dispatch_error().
    pub unsafe fn ok(&self) -> bool { self.status.ok() }

    /// If !ok(), returns a DispatchResponse with appropriate code and error
    /// which can be sent to the client as a response or notification.
    pub unsafe fn dispatch_error(&self, ret: Ptr<DispatchResponse>) {
        // TODO(johannes): Replace with DCHECK / similar?
        if self.status.ok() {
            DispatchResponse::success(ret);
            return;
        }
        if self.status.is_message_error() {
            {
                rt::object!(string, t = self.status.message());
                DispatchResponse::invalid_request(ret, t);
            }
            return;
        }
        rt::object!(string, t = self.status.to_ascii_string());
        DispatchResponse::parse_error(ret, t);
    }

    pub unsafe fn maybe_parse_property(&self, tokenizer: Ptr<CBORTokenizer>) -> bool {
        let property_name = tokenizer.get_string8();
        if span_equals(span_from(c"id".p()), property_name) {
            return self.maybe_parse_call_id(tokenizer);
        }
        if span_equals(span_from(c"method".p()), property_name) {
            return self.maybe_parse_method(tokenizer);
        }
        if span_equals(span_from(c"params".p()), property_name) {
            return self.maybe_parse_params(tokenizer);
        }
        if span_equals(span_from(c"sessionId".p()), property_name) {
            return self.maybe_parse_session_id(tokenizer);
        }
        self.m().status = Status::with_error(Error::MESSAGE_HAS_UNKNOWN_PROPERTY, tokenizer.status().pos);
        false
    }

    pub unsafe fn maybe_parse_call_id(&self, tokenizer: Ptr<CBORTokenizer>) -> bool {
        if self.has_call_id {
            self.m().status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, tokenizer.status().pos);
            return false;
        }
        tokenizer.next();
        if !matches!(tokenizer.token_tag(), CBORTokenTag::INT32) {
            self.m().status = Status::with_error(Error::MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY, tokenizer.status().pos);
            return false;
        }
        self.m().call_id = tokenizer.get_int32();
        self.m().has_call_id = true;
        tokenizer.next();
        true
    }

    pub unsafe fn maybe_parse_method(&self, tokenizer: Ptr<CBORTokenizer>) -> bool {
        if !self.method.empty() {
            self.m().status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, tokenizer.status().pos);
            return false;
        }
        tokenizer.next();
        if !matches!(tokenizer.token_tag(), CBORTokenTag::STRING8) {
            self.m().status =
                Status::with_error(Error::MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY, tokenizer.status().pos);
            return false;
        }
        self.m().method = tokenizer.get_string8();
        tokenizer.next();
        true
    }

    pub unsafe fn maybe_parse_params(&self, tokenizer: Ptr<CBORTokenizer>) -> bool {
        if self.params_seen {
            self.m().status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, tokenizer.status().pos);
            return false;
        }
        self.m().params_seen = true;
        tokenizer.next();
        if matches!(tokenizer.token_tag(), CBORTokenTag::NULL_VALUE) {
            tokenizer.next();
            return true;
        }
        if !matches!(tokenizer.token_tag(), CBORTokenTag::ENVELOPE) {
            self.m().status =
                Status::with_error(Error::MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY, tokenizer.status().pos);
            return false;
        }
        self.m().params = tokenizer.get_envelope();
        tokenizer.next();
        true
    }

    pub unsafe fn maybe_parse_session_id(&self, tokenizer: Ptr<CBORTokenizer>) -> bool {
        if !self.session_id.empty() {
            self.m().status = Status::with_error(Error::CBOR_DUPLICATE_MAP_KEY, tokenizer.status().pos);
            return false;
        }
        tokenizer.next();
        if !matches!(tokenizer.token_tag(), CBORTokenTag::STRING8) {
            self.m().status =
                Status::with_error(Error::MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY, tokenizer.status().pos);
            return false;
        }
        self.m().session_id = tokenizer.get_string8();
        tokenizer.next();
        true
    }

    /// Takes the fallthrough callback, if any.
    pub unsafe fn take_fallthrough_callback(&self, ret: Ptr<function_28>) {
        *ret.m() = function_28::new();
        let _result = rt::guard(ret);
        swap_i32(ret, self.fallthrough_callback.p());
        core::mem::forget(_result);
    }

    /// Takes the fallthrough callback and dispatches it with stored
    /// call/method/message. The associated_data is passed through to
    /// the other handling layer (not to be confused with the member
    /// associated_data which is the one to be passed to handlers
    /// during current dispatch).
    pub unsafe fn dispatch_fall_through(&self, associated_data: Ptr<string>) {
        rt::object!(function_28, t = self.take_fallthrough_callback());
        t.call(self.call_id, self.method, self.serialized, associated_data.to_basic_string_view());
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

rt::derives!(ProtocolError, base: Serializable);

impl ProtocolError {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProtocolErrorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROTOCOL_ERROR_VTABLE));
        self.data.destroy();
        self.dispatch_response.destroy();
        Serializable::destroy(self);
    }

    #[inline]
    pub unsafe fn new(dispatch_response: Ptr<DispatchResponse>) -> Self {
        let mut this = Self {
            base: Serializable::new(),
            dispatch_response: DispatchResponse::new_move(dispatch_response),
            data: string::new(),
            call_id: 0,
            has_call_id: false,
        };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_ERROR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(out, status.p()));
        encoder.handle_map_begin();
        if self.has_call_id {
            encoder.handle_string8(span_from(c"id".p()));
            encoder.handle_int32(self.call_id);
        }
        encoder.handle_string8(span_from(c"error".p()));
        encoder.handle_map_begin();
        encoder.handle_string8(span_from(c"code".p()));
        encoder.handle_int32(self.dispatch_response.code());
        encoder.handle_string8(span_from(c"message".p()));
        encoder.handle_string8(span_from_string(self.dispatch_response.message()));
        if !self.data.empty() {
            encoder.handle_string8(span_from(c"data".p()));
            encoder.handle_string8(span_from_string(self.data.p()));
        }
        encoder.handle_map_end();
        encoder.handle_map_end();
    }

    #[inline]
    pub unsafe fn set_call_id(&self, call_id: i32) {
        self.m().has_call_id = true;
        self.m().call_id = call_id;
    }

    #[inline]
    pub unsafe fn set_data(&self, data: Ptr<string>) { self.data.assign_move(data); }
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
    type_info: ptr::null(),
    slots: ProtocolErrorVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(ProtocolError as NewWithData<DispatchResponse>: new(dispatch_response: Ptr<DispatchResponse>) -> Self = Self::new);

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
    dispatch_response: Ptr<DispatchResponse>,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    rt::scoped!(unique_ptr<ProtocolError, default_delete<ProtocolError>>, protocol_error = make_unique_with_args_3::<ProtocolError, _>(dispatch_response));
    protocol_error.set_call_id(call_id);
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr(protocol_error.p())
}

pub unsafe fn create_error_response_with_state(
    call_id: i32,
    dispatch_response: Ptr<DispatchResponse>,
    state: Ptr<DeserializerState>,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    rt::scoped!(unique_ptr<ProtocolError, default_delete<ProtocolError>>, protocol_error = make_unique_with_args_3::<ProtocolError, _>(dispatch_response));
    protocol_error.set_call_id(call_id);
    // TODO(caseq): should we plumb the call name here?
    {
        rt::temp!(t, string);
        protocol_error.set_data({
            state.error_message(t.p(), make_span::<7>(Ptr::new(rt::literal(b"params\0"))));
            t.live()
        });
    }
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr(protocol_error.p())
}

pub unsafe fn create_error_notification(
    dispatch_response: Ptr<DispatchResponse>,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_3::<ProtocolError, _>(dispatch_response)).0,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Response {
    pub base: Serializable,
    pub call_id: i32,
    pub params: unique_ptr<Serializable, default_delete<Serializable>>,
}

rt::derives!(Response, base: Serializable);

impl Response {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ResponseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RESPONSE_VTABLE));
        self.params.destroy::<(), (), (), ()>();
        Serializable::destroy(self);
    }

    #[inline]
    pub unsafe fn new(call_id: i32, mut params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self {
        let _params = rt::guard(params.p());
        let mut this = Self { base: Serializable::new(), call_id, params: unique_ptr::new_move(params.p()) };
        this.vptr = Ptr::new(rt::table!(RESPONSE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(out, status.p()));
        encoder.handle_map_begin();
        encoder.handle_string8(span_from(c"id".p()));
        encoder.handle_int32(self.call_id);
        encoder.handle_string8(span_from(c"result".p()));
        if self.params.to_bool() {
            self.params.append_serialized(out);
        } else {
            encoder.handle_map_begin();
            encoder.handle_map_end();
        }
        encoder.handle_map_end();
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
    type_info: ptr::null(),
    slots: ResponseVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(Response as NewWithIsolateAndToken<i32, unique_ptr<Serializable, default_delete<Serializable>>>: new(call_id: i32, params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Notification {
    pub base: Serializable,
    pub method: Ptr<i8>,
    pub params: unique_ptr<Serializable, default_delete<Serializable>>,
}

rt::derives!(Notification, base: Serializable);

impl Notification {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NotificationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NOTIFICATION_VTABLE));
        self.params.destroy::<(), (), (), ()>();
        Serializable::destroy(self);
    }

    #[inline]
    pub unsafe fn new(method: Ptr<i8>, mut params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self {
        let _params = rt::guard(params.p());
        let mut this = Self { base: Serializable::new(), method, params: unique_ptr::new_move(params.p()) };
        this.vptr = Ptr::new(rt::table!(NOTIFICATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(out, status.p()));
        encoder.handle_map_begin();
        encoder.handle_string8(span_from(c"method".p()));
        encoder.handle_string8(span_from(self.method));
        encoder.handle_string8(span_from(c"params".p()));
        if self.params.to_bool() {
            self.params.append_serialized(out);
        } else {
            encoder.handle_map_begin();
            encoder.handle_map_end();
        }
        encoder.handle_map_end();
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
    type_info: ptr::null(),
    slots: NotificationVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(Notification as NewWithIsolateAndToken<Ptr<i8>, unique_ptr<Serializable, default_delete<Serializable>>>: new(method: Ptr<i8>, params: unique_ptr<Serializable, default_delete<Serializable>>) -> Self = Self::new);

pub unsafe fn create_response(
    call_id: i32,
    mut params: unique_ptr<Serializable, default_delete<Serializable>>,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    let _params = rt::guard(params.p());
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_ref::<Response, _, _, _>(call_id, params.p())).0,
    ))
}

pub unsafe fn create_notification(
    method: Ptr<i8>,
    mut params: unique_ptr<Serializable, default_delete<Serializable>>,
) -> unique_ptr<Serializable, default_delete<Serializable>> {
    let _params = rt::guard(params.p());
    unique_ptr::<Serializable, default_delete<Serializable>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_ref::<Notification, _, _, _>(method, params.p())).0,
    ))
}

impl WeakPtr {
    /// =============================================================================
    /// DomainDispatcher - Dispatching betwen protocol methods within a domain.
    /// =============================================================================
    pub unsafe fn construct(&self, dispatcher: Ptr<DomainDispatcher>) { self.m().dispatcher = dispatcher; }

    pub unsafe fn destroy(&self) {
        if !self.dispatcher.is_null() {
            self.dispatcher.weak_ptrs.erase_value(Ptr::to(&mut { self.p() }));
        }
    }
}

impl DomainDispatcherCallback {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_DISPATCHER_CALLBACK_VTABLE));
        self.fallthrough_callback.destroy();
        self.message.destroy();
        self.backend_impl.destroy::<(), (), (), ()>();
    }

    pub unsafe fn dispose(&self) { self.backend_impl.assign_ptrrtcvoid(Ptr::null()); }

    /// |method| must point at static storage (a C++ string literal in practice).
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_DISPATCHER_CALLBACK_VTABLE));
        self.m().backend_impl = unique_ptr::new_move(backend_impl.p());
        self.m().call_id = dispatchable.call_id();
        self.m().method = dispatchable.method();
        self.m().message =
            vector::with_first_first_wrap_iter(dispatchable.serialized().begin(), dispatchable.serialized().end());
        dispatchable.take_fallthrough_callback(self.fallthrough_callback.p());
    }

    pub unsafe fn send_if_active(
        &self,
        mut partial_message: unique_ptr<Serializable, default_delete<Serializable>>,
        response: Ptr<DispatchResponse>,
    ) {
        let _partial_message = rt::guard(partial_message.p());
        if !self.backend_impl.to_bool() || self.backend_impl.arrow().get().is_null() {
            return;
        }
        self.backend_impl.arrow().get().send_response(
            self.call_id,
            response,
            unique_ptr::new_move(partial_message.p()),
        );
        self.backend_impl.assign_ptrrtcvoid(Ptr::null());
    }

    pub unsafe fn fall_through_if_active(&self) {
        if !self.backend_impl.to_bool() || self.backend_impl.arrow().get().is_null() {
            return;
        }
        // Fallthrough callback may be retaining session which outlives backend.
        // TODO(caseq): handle fall-through associated data for async callbacks.
        self.fallthrough_callback.call(
            self.call_id,
            self.method,
            span_from_vector(self.message.p()),
            string_view::new(),
        );
        self.fallthrough_callback.assign(Ptr::null());
        self.backend_impl.assign_ptrrtcvoid(Ptr::null());
    }
}

impl DomainDispatcher {
    pub unsafe fn construct(&self, frontend_channel: Ptr<FrontendChannel>) {
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_DISPATCHER_VTABLE));
        self.m().frontend_channel = frontend_channel;
        self.m().weak_ptrs = UnorderedSetWeakPtr::new();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DomainDispatcherVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_DISPATCHER_VTABLE));
        self.clear_frontend();
        self.weak_ptrs.destroy();
    }

    /// Sends a response to the client via the channel.
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        response: Ptr<DispatchResponse>,
        mut result: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _result = rt::guard(result.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = unique_ptr::<Serializable, default_delete<Serializable>>::new());
        if response.is_error() {
            serializable.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(create_error_response(
                    call_id,
                    Ptr::to(&mut rt::scoped(DispatchResponse::new_copy(response)).0),
                ))
                .0,
            ));
        } else {
            serializable.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(create_response(call_id, unique_ptr::new_move(result.p()))).0,
            ));
        }
        self.frontend_channel.send_protocol_response(call_id, unique_ptr::new_move(serializable.p()));
    }

    pub unsafe fn report_invalid_params(&self, dispatchable: Ptr<Dispatchable>, state: Ptr<DeserializerState>) {
        if !self.frontend_channel.is_null() {
            rt::temp!(t, string);
            rt::temp!(t_2, DispatchResponse);
            self.frontend_channel.send_protocol_response(
                dispatchable.call_id(),
                create_error_response_with_state(
                    dispatchable.call_id(),
                    {
                        *t.p().m() = string::with_value(c"Invalid parameters".p(), rt::zeroed!(allocator<i8>));
                        DispatchResponse::invalid_params(t_2.p(), t.live());
                        t_2.live()
                    },
                    state,
                ),
            );
        }
    }

    pub unsafe fn clear_frontend(&self) {
        self.m().frontend_channel = Ptr::null();
        let begin = self.weak_ptrs.begin_mut();
        let end = self.weak_ptrs.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let weak = begin.deref();
            (*weak).dispose();
            begin.inc();
        }
        self.weak_ptrs.clear();
    }

    pub unsafe fn weak_ptr(&self) -> unique_ptr<WeakPtr, default_delete<WeakPtr>> {
        let mut weak = make_unique_weak_ptr(self.p());
        let _weak = rt::guard(weak.p());
        self.weak_ptrs.insert(Ptr::to(&mut weak.get()));
        core::mem::forget(_weak);
        weak
    }
}

impl UberDispatcher {
    /// |frontend_hannel| can't be nullptr.
    /// =============================================================================
    /// UberDispatcher - dispatches between domains (backends).
    /// =============================================================================
    pub unsafe fn construct(&self, frontend_channel: Ptr<FrontendChannel>) {
        self.m().vptr = Ptr::new(rt::table!(UBER_DISPATCHER_VTABLE));
        self.m().frontend_channel = frontend_channel;
        self.m().redirects = VectorU8PairU8::new();
        self.m().dispatchers = vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::new();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UBER_DISPATCHER_VTABLE));
        self.dispatchers.destroy_2();
        self.redirects.destroy();
    }
}

pub const NOT_FOUND: usize = usize::MAX;

pub unsafe fn dot_idx(method: span<u8>) -> usize {
    let p = memchr(method.data().cast(), b'.' as i32, method.size());
    if !p.is_null() { rt::ptr_diff(p.cast::<u8>(), method.data()) as usize } else { NOT_FOUND }
}

impl UberDispatcher {
    /// Dispatches the provided |dispatchable| considering all redirects and domain
    /// handlers registered with this uber dispatcher. Also see |DispatchResult|.
    /// |dispatchable.ok()| must hold - callers must check this separately and
    /// deal with errors.
    pub unsafe fn dispatch(&self, dispatchable: Ptr<Dispatchable>) {
        let method = find_by_first_with_default_value(
            self.redirects.p(),
            dispatchable.method(),
            /* default_value= */ dispatchable.method(),
        );
        let dot_idx = self::dot_idx(method);
        if dot_idx != NOT_FOUND {
            let domain = method.subspan(0, dot_idx);
            let command = method.subspan(dot_idx + 1, DYNAMIC_EXTENT);
            let dispatcher = find_by_first(self.dispatchers.p(), domain);
            if !dispatcher.is_null() {
                if dispatcher.dispatch(command, dispatchable) {
                    return;
                }
            }
        }
        rt::object!(function_28, fallthrough = dispatchable.take_fallthrough_callback());
        if fallthrough.to_bool() {
            fallthrough.call(
                dispatchable.call_id(),
                dispatchable.method(),
                dispatchable.serialized(),
                string_view::new(),
            );
        } else {
            self.send_method_not_found(dispatchable.call_id(), method);
        }
    }

    pub unsafe fn send_method_not_found(&self, call_id: i32, method: span<u8>) {
        let frontend_channel = self.frontend_channel;
        rt::scoped!(string, t = string::with_first(method.begin(), method.end(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_3 = add_str(c"'".p(), t.p()));
        rt::object!(string, t_2 = add_string(t_3, c"' wasn't found".p()));
        rt::object!(t_4 = DispatchResponse::method_not_found(t_2));
        frontend_channel.send_protocol_response(call_id, create_error_response(call_id, t_4));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstLessThan<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> FirstLessThan<T> {
    #[inline]
    pub unsafe fn call(&self, left: Ptr<pair<span<u8>, T>>, right: Ptr<pair<span<u8>, T>>) -> bool {
        span_less_than(left.first, right.first)
    }
}

impl UberDispatcher {
    /// Invoked from generated code for wiring domain backends; that is,
    /// connecting domain handlers to an uber dispatcher.
    /// See <domain-namespace>::Dispatcher::Wire(UberDispatcher*,Backend*).
    pub unsafe fn wire_backend(
        &self,
        domain: span<u8>,
        sorted_redirects: Ptr<VectorU8PairU8>,
        mut dispatcher: unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>,
    ) {
        let _dispatcher = rt::guard(dispatcher.p());
        let it = self.redirects.insert_copy_with_last_wrap_iter_ptr_2(
            WrapIterU8Span::from_ptr(self.redirects.end_mut()),
            sorted_redirects.begin(),
            sorted_redirects.end(),
        );
        inplace_merge(self.redirects.begin_mut(), it, self.redirects.end_mut(), rt::zeroed!(FirstLessThan<span<u8>>));
        let jt = self.dispatchers.insert(
            __wrap_iter::from_ptr(self.dispatchers.end_mut()),
            Ptr::to(
                &mut rt::scoped(make_pair::<
                    Ptr<span<u8>>,
                    unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>,
                    _,
                    _,
                    span<u8>,
                    unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>,
                >(domain, dispatcher.p()))
                .0,
            ),
        );
        inplace_merge(
            self.dispatchers.begin_mut(),
            jt,
            self.dispatchers.end_mut(),
            rt::zeroed!(FirstLessThan<unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>),
        );
    }
}
