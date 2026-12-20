// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/protocol_core.cc, third_party/inspector_protocol/crdtp/protocol_core.h

use crate::gen_::src::inspector::protocol::Console::ConsoleMessage;
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocation, DebugSymbols, Location, LocationRange, ResolvedBreakpoint, Scope, ScriptPosition, SearchMatch,
    WasmDisassemblyChunk, continueToLocationParams, disassembleWasmModuleParams, enableParams,
    evaluateOnCallFrameParams, getPossibleBreakpointsParams, getScriptSourceParams, getStackTraceParams,
    getWasmBytecodeParams, nextWasmDisassemblyChunkParams, pauseOnAsyncCallParams, removeBreakpointParams,
    restartFrameParams, resumeParams, searchInContentParams, setAsyncCallStackDepthParams,
    setBlackboxExecutionContextsParams, setBlackboxPatternsParams, setBlackboxedRangesParams, setBreakpointByUrlParams,
    setBreakpointOnFunctionCallParams, setBreakpointParams, setBreakpointsActiveParams,
    setInstrumentationBreakpointParams, setPauseOnExceptionsParams, setReturnValueParams, setScriptSourceParams,
    setSkipAllPausesParams, setVariableValueParams, stepIntoParams, stepOverParams,
};
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    SamplingHeapProfile, SamplingHeapProfileNode, SamplingHeapProfileSample, addInspectedHeapObjectParams,
    getHeapObjectIdParams, getObjectByHeapObjectIdParams, startSamplingParams, startTrackingHeapObjectsParams,
    stopTrackingHeapObjectsParams, takeHeapSnapshotParams,
};
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, FunctionCoverage, PositionTickInfo, Profile, ProfileNode, ScriptCoverage, setSamplingIntervalParams,
    startPreciseCoverageParams,
};
use crate::gen_::src::inspector::protocol::Protocol::{
    DictionaryValue, ProtocolTypeTraits_DictionaryValue, ProtocolTypeTraits_Value, Value,
};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, CallFrame, CustomPreview, DeepSerializedValue, EntryPreview, ExceptionDetails,
    ExecutionContextDescription, InternalPropertyDescriptor, ObjectPreview, PrivatePropertyDescriptor,
    PropertyDescriptor, PropertyPreview, RemoteObject, SerializationOptions, StackTrace, StackTraceId,
    addBindingParams, awaitPromiseParams, callFunctionOnParams, compileScriptParams, evaluateParams,
    getExceptionDetailsParams, getPropertiesParams, globalLexicalScopeNamesParams, queryObjectsParams,
    releaseObjectGroupParams, releaseObjectParams, removeBindingParams, runScriptParams,
    setCustomObjectFormatterEnabledParams, setMaxCallStackSizeToCaptureParams,
};
use crate::gen_::src::inspector::protocol::Schema::Domain;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_const_vector_u8;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::src::copies::lib::__algorithm::lower_bound::lower_bound_const_Field_ptr_93c7;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u8_ptr;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_vector_unique_ptr_CallFrame_0_712_275ff, __Cr_unique_ptr_CallFrame_2b440,
    __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_DeepSerializedValue_2f7ec, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_f5056,
    __Cr_unique_ptr_StackTraceId_8b5b0, __Cr_unique_ptr_StackTrace_d8333,
    __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100, __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    make_unique_04b1, make_unique_0b4d, make_unique_0dfa, make_unique_1a11, make_unique_2125, make_unique_5151,
    make_unique_64bf, make_unique_712d, make_unique_72f4, make_unique_8418, make_unique_cebf,
    make_unique_vector_String16_0, make_unique_vector_i32_0, make_unique_vector_unique_ptr_CallArgument_0,
    make_unique_vector_unique_ptr_EntryPreview_0, make_unique_vector_unique_ptr_ProfileNode_0,
    make_unique_vector_unique_ptr_Scope_0, unique_ptr_1129, unique_ptr_13db, unique_ptr_37ce, unique_ptr_4769,
    unique_ptr_51e9, unique_ptr_61b4, unique_ptr_BreakLocation, unique_ptr_CallArgument, unique_ptr_ConsoleMessage,
    unique_ptr_CoverageRange, unique_ptr_CustomPreview, unique_ptr_DebugSymbols, unique_ptr_DeferredMessage,
    unique_ptr_DictionaryValue, unique_ptr_EntryPreview, unique_ptr_ExceptionDetails,
    unique_ptr_ExecutionContextDescription, unique_ptr_FunctionCoverage, unique_ptr_InternalPropertyDescriptor,
    unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_ObjectPreview, unique_ptr_PositionTickInfo,
    unique_ptr_PrivatePropertyDescriptor, unique_ptr_Profile, unique_ptr_ProfileNode, unique_ptr_PropertyPreview,
    unique_ptr_ResolvedBreakpoint, unique_ptr_SamplingHeapProfile, unique_ptr_SamplingHeapProfileNode,
    unique_ptr_SamplingHeapProfileSample, unique_ptr_Scope, unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition,
    unique_ptr_Serializable, unique_ptr_SerializationOptions, unique_ptr_Value, unique_ptr_WasmDisassemblyChunk,
    unique_ptr_c51f, unique_ptr_d8fe, unique_ptr_f3a3, unique_ptr_vector_String16, unique_ptr_vector_i32,
    unique_ptr_vector_unique_ptr_BreakLocation, unique_ptr_vector_unique_ptr_CallArgument,
    unique_ptr_vector_unique_ptr_CoverageRange, unique_ptr_vector_unique_ptr_DebugSymbols,
    unique_ptr_vector_unique_ptr_Domain, unique_ptr_vector_unique_ptr_EntryPreview,
    unique_ptr_vector_unique_ptr_Location, unique_ptr_vector_unique_ptr_LocationRange,
    unique_ptr_vector_unique_ptr_ProfileNode, unique_ptr_vector_unique_ptr_RemoteObject,
    unique_ptr_vector_unique_ptr_Scope, unique_ptr_vector_unique_ptr_ScriptCoverage,
    unique_ptr_vector_unique_ptr_ScriptPosition, unique_ptr_vector_unique_ptr_SearchMatch,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_Binary, __optional_storage_base_String16, optional_Binary, optional_String16,
    optional_bool, optional_f64,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_unique_ptr_CallFrame_38dbf, __Cr_vector_unique_ptr_CallFrame_bff3d,
    __Cr_vector_unique_ptr_Domain_d7375, __Cr_vector_unique_ptr_SearchMatch_c7530, vector_0004, vector_002f,
    vector_String16, vector_c41a, vector_db6f, vector_i32, vector_span_const_i8, vector_u8,
    vector_unique_ptr_BreakLocation, vector_unique_ptr_CallArgument, vector_unique_ptr_CoverageRange,
    vector_unique_ptr_DebugSymbols, vector_unique_ptr_EntryPreview, vector_unique_ptr_FunctionCoverage,
    vector_unique_ptr_Location, vector_unique_ptr_LocationRange, vector_unique_ptr_PositionTickInfo,
    vector_unique_ptr_ProfileNode, vector_unique_ptr_PropertyDescriptor, vector_unique_ptr_PropertyPreview,
    vector_unique_ptr_RemoteObject, vector_unique_ptr_ResolvedBreakpoint, vector_unique_ptr_Scope,
    vector_unique_ptr_ScriptCoverage, vector_unique_ptr_ScriptPosition,
};
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, ProtocolTypeTraits_Binary, ProtocolTypeTraits_String16};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenizer, EncodeDouble, EncodeFalse, EncodeIndefiniteLengthArrayStart, EncodeIndefiniteLengthMapStart,
    EncodeInt32, EncodeStop, EncodeString8, EncodeTrue, EnvelopeEncoder, cbor_token_tag,
};
use crate::third_party::inspector_protocol::crdtp::serializable::{Serializable, Serializable_vtable};
use crate::third_party::inspector_protocol::crdtp::span::{SpanEquals, SpanLessThan};
use crate::third_party::inspector_protocol::crdtp::status::{
    Error, Status, StatusOr_unique_ptr_Location, StatusOr_unique_ptr_PropertyPreview, error,
};

impl DeserializerState {
    pub unsafe fn ctor(this: *mut Self, bytes: *mut vector_u8) {
        (*this).storage_ = shared_ptr_const_vector_u8::new_vector_u8_0(rt::new_at(
            rt::operator_new(size_of::<vector_u8>()) as *mut vector_u8,
            vector_u8::new_vector_u8_ref(bytes),
        ));
        CBORTokenizer::ctor(
            &raw mut (*this).tokenizer_,
            span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_674c9((*this).storage_.op_deref()),
        );
        (*this).status_ = Status::new();
        (*this).field_path_ = vector_span_const_i8::new();
    }

    pub unsafe fn ctor_shared_ptr_const_vector_u8(
        this: *mut Self,
        mut storage: shared_ptr_const_vector_u8,
        span: span_const_u8,
    ) {
        let _storage = rt::guard(&raw mut storage);
        (*this).storage_ = shared_ptr_const_vector_u8::__Cr_new_shared_ptr_const_vector_u8_ref_35982(&raw mut storage);
        CBORTokenizer::ctor(&raw mut (*this).tokenizer_, span);
        (*this).status_ = Status::new();
        (*this).field_path_ = vector_span_const_i8::new();
    }

    pub unsafe fn RegisterError(this: *mut Self, error: Error) {
        if CBORTokenizer::Status(&raw const (*this).tokenizer_).ok() {
            (*this).status_ = Status::new_Error(error, CBORTokenizer::Status(&raw const (*this).tokenizer_).pos);
        }
    }

    pub unsafe fn RegisterFieldPath(this: *mut Self, name: span_const_i8) {
        vector_span_const_i8::push_back(&raw mut (*this).field_path_, &raw const name);
    }

    pub unsafe fn ErrorMessage(ret: *mut string, this: *const Self, message_name: span_const_i8) {
        string::ctor_0(ret, c"Failed to deserialize ".as_ptr(), rt::zeroed!(allocator_i8));
        let _msg = rt::guard(ret);
        string::append___wrap_iter_const_i8_ptr_0(ret, message_name.begin(), message_name.end());
        let mut field: i32 = (vector_span_const_i8::size(&raw const (*this).field_path_) as i32).wrapping_sub(1);
        while field >= 0 {
            string::append(ret, c".".as_ptr());
            string::append___wrap_iter_const_i8_ptr_0(
                ret,
                (*vector_span_const_i8::op_index(&raw const (*this).field_path_, field as usize)).begin(),
                (*vector_span_const_i8::op_index(&raw const (*this).field_path_, field as usize)).end(),
            );
            field = field.wrapping_sub(1);
        }
        let s = Self::status(this);
        if !s.ok() {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c" - ".as_ptr(), {
                    Status::ToASCIIString(t_2.p(), &raw const s);
                    t_2.live()
                });
                string::op_add_assign_string_ref(ret, t_1.live())
            };
        }
        _msg.forget();
    }

    pub unsafe fn status(this: *const Self) -> Status {
        if !CBORTokenizer::Status(&raw const (*this).tokenizer_).ok() {
            return CBORTokenizer::Status(&raw const (*this).tokenizer_);
        }
        (*this).status_
    }
}

#[inline]
pub unsafe fn GetMandatoryFieldMask(fields: *const DeserializerDescriptor_Field, count: usize) -> i32 {
    let mut mask: i32 = 0;
    for i in 0..count {
        if !(*fields.add(i)).is_optional {
            mask |= 1i32.wrapping_shl(i as u32);
        }
    }
    mask
}

impl DeserializerDescriptor {
    pub unsafe fn ctor(this: *mut Self, fields: *const DeserializerDescriptor_Field, field_count: usize) {
        (*this).fields_ = fields;
        (*this).field_count_ = field_count;
        (*this).mandatory_field_mask_ = GetMandatoryFieldMask(fields, field_count);
    }

    pub unsafe fn Deserialize(this: *const Self, state: *mut DeserializerState, obj: *mut rt::c_void) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        // As a special compatibility quirk, allow empty objects if
        // no mandatory fields are required.
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::DONE && (*this).mandatory_field_mask_ == 0 {
            return true;
        }
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::MAP_START {
            DeserializerState::RegisterError(state, error::CBOR_MAP_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        let mut seen_mandatory_fields: i32 = 0;
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STRING8 {
                DeserializerState::RegisterError(state, error::CBOR_INVALID_MAP_KEY);
                return false;
            }
            let u_key = CBORTokenizer::GetString8(tokenizer);
            let key = span_const_i8::new_const_i8_ptr(u_key.data() as *const i8, u_key.size());
            CBORTokenizer::Next(tokenizer);
            if !Self::DeserializeField(this, state, key, &raw mut seen_mandatory_fields, obj) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        // Only compute mandatory fields once per type.
        let mut missing_fields: i32 = seen_mandatory_fields ^ (*this).mandatory_field_mask_;
        if missing_fields != 0 {
            let mut idx: i32 = 0;
            while (missing_fields & 1) == 0 {
                missing_fields >>= 1;
                idx = idx.wrapping_add(1);
            }
            DeserializerState::RegisterError(state, error::BINDINGS_MANDATORY_FIELD_MISSING);
            DeserializerState::RegisterFieldPath(state, (*(*this).fields_.offset(idx as isize)).name);
            return false;
        }
        true
    }

    pub unsafe fn DeserializeField(
        this: *const Self,
        state: *mut DeserializerState,
        name: span_const_i8,
        seen_mandatory_fields: *mut i32,
        obj: *mut rt::c_void,
    ) -> bool {
        // TODO(caseq): consider checking if the sought field is the one
        // after the last deserialized.
        let begin = (*this).fields_;
        let end: *const DeserializerDescriptor_Field = (*this).fields_.add((*this).field_count_);
        let entry = lower_bound_const_Field_ptr_93c7(
            begin,
            end,
            &raw const name,
            DeserializerDescriptor_DeserializeField_Lambda { _empty: 0 },
        );
        // Unknown field is not an error -- we may be working against an
        // implementation of a later version of the protocol.
        // TODO(caseq): support unknown arrays and maps not enclosed by an envelope.
        if entry == end || !SpanEquals((*entry).name, name) {
            return true;
        }
        if !rt::known((*entry).deserializer)(state, obj) {
            DeserializerState::RegisterFieldPath(state, name);
            return false;
        }
        if !(*entry).is_optional {
            *seen_mandatory_fields |= 1i32.wrapping_shl(rt::ptr_diff(entry, begin) as u32);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerDescriptor_DeserializeField_Lambda {
    pub _empty: u8,
}

impl DeserializerDescriptor_DeserializeField_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        field_desc: *const DeserializerDescriptor_Field,
        field_name: span_const_i8,
    ) -> bool {
        SpanLessThan((*field_desc).name, field_name)
    }
}

impl ProtocolTypeTraits_bool {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut bool) -> bool {
        let tag = CBORTokenizer::TokenTag(DeserializerState::tokenizer(state));
        if tag == cbor_token_tag::TRUE_VALUE {
            *value = true;
            return true;
        }
        if tag == cbor_token_tag::FALSE_VALUE {
            *value = false;
            return true;
        }
        DeserializerState::RegisterError(state, error::BINDINGS_BOOL_VALUE_EXPECTED);
        false
    }

    pub unsafe fn Serialize(value: bool, bytes: *mut vector_u8) {
        vector_u8::__Cr_push_back_u8_ref_069f1(bytes, &mut if value { EncodeTrue() } else { EncodeFalse() });
    }
}

impl ProtocolTypeTraits_i32 {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut i32) -> bool {
        if CBORTokenizer::TokenTag(DeserializerState::tokenizer(state)) != cbor_token_tag::INT32 {
            DeserializerState::RegisterError(state, error::BINDINGS_INT32_VALUE_EXPECTED);
            return false;
        }
        *value = CBORTokenizer::GetInt32(DeserializerState::tokenizer(state));
        true
    }

    pub unsafe fn Serialize(value: i32, bytes: *mut vector_u8) { EncodeInt32(value, bytes); }
}

impl ContainerSerializer {
    pub unsafe fn ctor(this: *mut Self, bytes: *mut vector_u8, tag: u8) {
        (*this).bytes_ = bytes;
        (*this).envelope_ = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut (*this).envelope_, (*this).bytes_);
        vector_u8::__Cr_push_back_u8_ref_b487e((*this).bytes_, &raw const tag);
    }

    pub unsafe fn EncodeStop(this: *mut Self) {
        vector_u8::__Cr_push_back_u8_ref_069f1((*this).bytes_, &mut EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut (*this).envelope_, (*this).bytes_);
    }
}

impl ObjectSerializer {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).owned_bytes_ = vector_u8::new();
        ContainerSerializer::ctor(
            &raw mut (*this).serializer_,
            &raw mut (*this).owned_bytes_,
            EncodeIndefiniteLengthMapStart(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) { vector_u8::dtor(&raw mut (*this).owned_bytes_); }

    pub unsafe fn Finish(this: *mut Self) -> unique_ptr_Serializable {
        ContainerSerializer::EncodeStop(&raw mut (*this).serializer_);
        Serializable::From(&mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut (*this).owned_bytes_)).0)
    }
}

impl ProtocolTypeTraits_f64 {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut f64) -> bool {
        // Double values that round-trip through JSON may end up getting represented
        // as an int32 (SIGNED, UNSIGNED) on the wire in CBOR. Therefore, we also
        // accept an INT32 here.
        if CBORTokenizer::TokenTag(DeserializerState::tokenizer(state)) == cbor_token_tag::INT32 {
            *value = CBORTokenizer::GetInt32(DeserializerState::tokenizer(state)) as f64;
            return true;
        }
        if CBORTokenizer::TokenTag(DeserializerState::tokenizer(state)) != cbor_token_tag::DOUBLE {
            DeserializerState::RegisterError(state, error::BINDINGS_DOUBLE_VALUE_EXPECTED);
            return false;
        }
        *value = CBORTokenizer::GetDouble(DeserializerState::tokenizer(state));
        true
    }

    pub unsafe fn Serialize(value: f64, bytes: *mut vector_u8) { EncodeDouble(value, bytes); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessage_vtable {
    pub AppendSerialized: unsafe fn(*const IncomingDeferredMessage, *mut vector_u8),
    pub destroy: unsafe fn(*mut IncomingDeferredMessage),
    pub delete: unsafe fn(*mut IncomingDeferredMessage),
    pub MakeDeserializer: unsafe fn(*mut DeserializerState, *const IncomingDeferredMessage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessage {
    pub base: DeferredMessage,
    pub storage_: shared_ptr_const_vector_u8,
    pub span_: span_const_u8,
}

pub static IncomingDeferredMessage_VTABLE: rt::Const<(rt::VTable<IncomingDeferredMessage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncomingDeferredMessage_vtable {
            AppendSerialized: IncomingDeferredMessage::AppendSerialized,
            destroy: IncomingDeferredMessage::dtor,
            delete: |p0| unsafe {
                IncomingDeferredMessage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            MakeDeserializer: IncomingDeferredMessage::MakeDeserializer,
        },
    },));

impl IncomingDeferredMessage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const IncomingDeferredMessage_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_const_vector_u8::dtor(&raw mut (*this).storage_);
        DeferredMessage::dtor(this as *mut DeferredMessage);
    }

    // Creates the state from the part of another message.
    // Note storage is opaque and is mostly to retain ownership.
    // It may be null in case caller owns the memory and will dispose
    // of the message synchronously.
    #[inline]
    pub unsafe fn new(mut storage: shared_ptr_const_vector_u8, span: span_const_u8) -> Self {
        let _storage = rt::guard(&raw mut storage);
        let mut this = Self {
            base: DeferredMessage::new(),
            storage_: shared_ptr_const_vector_u8::__Cr_new_shared_ptr_const_vector_u8_ref_9d573(storage),
            span_: span,
        };
        this.base.base.vptr = &raw const IncomingDeferredMessage_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn MakeDeserializer(ret: *mut DeserializerState, this: *const Self) {
        DeserializerState::ctor_shared_ptr_const_vector_u8(
            ret,
            shared_ptr_const_vector_u8::__Cr_new_shared_ptr_const_vector_u8_ref_9d573((*this).storage_),
            (*this).span_,
        );
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_u8) {
        vector_u8::insert___wrap_iter_const_u8_ptr_0(
            out,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(out)),
            (*this).span_.begin(),
            (*this).span_.end(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutgoingDeferredMessage_vtable {
    pub AppendSerialized: unsafe fn(*const OutgoingDeferredMessage, *mut vector_u8),
    pub destroy: unsafe fn(*mut OutgoingDeferredMessage),
    pub delete: unsafe fn(*mut OutgoingDeferredMessage),
    pub MakeDeserializer: unsafe fn(*mut DeserializerState, *const OutgoingDeferredMessage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutgoingDeferredMessage {
    pub base: DeferredMessage,
    pub serializable_: unique_ptr_Serializable,
}

pub static OutgoingDeferredMessage_VTABLE: rt::Const<(rt::VTable<OutgoingDeferredMessage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OutgoingDeferredMessage_vtable {
            AppendSerialized: OutgoingDeferredMessage::AppendSerialized,
            destroy: OutgoingDeferredMessage::dtor,
            delete: |p0| unsafe {
                OutgoingDeferredMessage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            MakeDeserializer: OutgoingDeferredMessage::MakeDeserializer,
        },
    },));

impl OutgoingDeferredMessage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const OutgoingDeferredMessage_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Serializable::dtor(&raw mut (*this).serializable_);
        DeferredMessage::dtor(this as *mut DeferredMessage);
    }

    #[inline]
    pub unsafe fn new(mut serializable: unique_ptr_Serializable) -> Self {
        let _serializable = rt::guard(&raw mut serializable);
        let mut this =
            Self { base: DeferredMessage::new(), serializable_: unique_ptr_Serializable::new(&raw mut serializable) };
        this.base.base.vptr = &raw const OutgoingDeferredMessage_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn MakeDeserializer(ret: *mut DeserializerState, this: *const Self) {
        {
            rt::temp!(t_1, vector_u8);
            Serializable::Serialize(t_1.p(), (*this).serializable_.op_arrow());
            DeserializerState::ctor(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_u8) {
        let this_1 = (*this).serializable_.op_arrow() as *const Serializable;
        ((**(this_1 as *const *const Serializable_vtable)).AppendSerialized)(this_1, out);
    }
}

impl DeferredMessage {
    // static
    pub unsafe fn FromSerializable(mut serializeable: unique_ptr_Serializable) -> unique_ptr_DeferredMessage {
        let _serializeable = rt::guard(&raw mut serializeable);
        unique_ptr_DeferredMessage::new_2279(&mut rt::scoped(make_unique_1a11(&raw mut serializeable)).0)
    }

    // static
    pub unsafe fn FromSpan(mut bytes: span_const_u8) -> unique_ptr_DeferredMessage {
        unique_ptr_DeferredMessage::new_d238(
            &mut rt::scoped(make_unique_5151(&mut std::ptr::null_mut::<rt::c_void>(), &raw mut bytes)).0,
        )
    }
}

impl ProtocolTypeTraits_unique_ptr_DeferredMessage {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_DeferredMessage) -> bool {
        if CBORTokenizer::TokenTag(DeserializerState::tokenizer(state)) != cbor_token_tag::ENVELOPE {
            DeserializerState::RegisterError(state, error::CBOR_INVALID_ENVELOPE);
            return false;
        }
        let p_1 = DeserializerState::storage(state);
        let mut t_3: span_const_u8 = CBORTokenizer::GetEnvelope(DeserializerState::tokenizer(state));
        unique_ptr_DeferredMessage::op_assign_7e1b(value, &mut rt::scoped(make_unique_72f4(*p_1, &raw mut t_3)).0);
        true
    }
}

impl ProtocolTypeTraits_DeferredMessage {
    pub unsafe fn Serialize(value: *const DeferredMessage, bytes: *mut vector_u8) {
        ((**(value as *const *const Serializable_vtable)).AppendSerialized)(value as *const Serializable, bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerState {
    pub storage_: shared_ptr_const_vector_u8,
    pub tokenizer_: CBORTokenizer,
    pub status_: Status,
    pub field_path_: vector_span_const_i8,
}

impl rt::Destroy for DeserializerState {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializerState) { DeserializerState::dtor(this) }
}

impl DeserializerState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_span_const_i8::dtor(&raw mut (*this).field_path_);
        CBORTokenizer::dtor(&raw mut (*this).tokenizer_);
        shared_ptr_const_vector_u8::dtor(&raw mut (*this).storage_);
    }

    #[inline]
    pub unsafe fn storage(this: *const Self) -> *const shared_ptr_const_vector_u8 { &raw const (*this).storage_ }

    #[inline]
    pub unsafe fn tokenizer(this: *mut Self) -> *mut CBORTokenizer { &raw mut (*this).tokenizer_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerSerializer {
    pub bytes_: *mut vector_u8,
    pub envelope_: EnvelopeEncoder,
}

impl ContainerSerializer {
    #[inline]
    pub unsafe fn AddField_bool(this: *mut Self, field_name: span_const_i8, value: *const bool) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_bool::Serialize(*value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_f64(this: *mut Self, field_name: span_const_i8, value: *const f64) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_f64::Serialize(*value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_i32(this: *mut Self, field_name: span_const_i8, value: *const i32) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_i32::Serialize(*value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_i32(this: *mut Self, field_name: span_const_i8, value: *const vector_i32) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_i32::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_BreakLocation(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_BreakLocation,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_BreakLocation::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_362f1(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const __Cr_vector_unique_ptr_CallFrame_38dbf,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_c726d::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_DebugSymbols(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_DebugSymbols,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_DebugSymbols::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Location(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_Location,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_Location::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_f508(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_ResolvedBreakpoint,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_9462::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Scope(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_Scope,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_Scope::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_SearchMatch(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const __Cr_vector_unique_ptr_SearchMatch_c7530,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_SearchMatch::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_f0c2(this: *mut Self, field_name: span_const_i8, value: *const vector_002f) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_f013::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_606a(this: *mut Self, field_name: span_const_i8, value: *const vector_c41a) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_bbe1::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_CoverageRange(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_CoverageRange,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_CoverageRange::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_fc8f(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_FunctionCoverage,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_1659::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_e400(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_PositionTickInfo,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_0b75::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ProfileNode(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_ProfileNode,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_ProfileNode::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ScriptCoverage(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_ScriptCoverage,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_ScriptCoverage::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_30e06(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const __Cr_vector_unique_ptr_CallFrame_bff3d,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_08fba::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_EntryPreview(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_EntryPreview,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_EntryPreview::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_4d15(this: *mut Self, field_name: span_const_i8, value: *const vector_db6f) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_93a0::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_7a60(this: *mut Self, field_name: span_const_i8, value: *const vector_0004) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_ffa3::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_dc6f(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_PropertyDescriptor,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_98d6::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_83c4(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_PropertyPreview,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_06b0::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_RemoteObject(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const vector_unique_ptr_RemoteObject,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_RemoteObject::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Domain(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const __Cr_vector_unique_ptr_Domain_d7375,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_unique_ptr_Domain::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_String16(this: *mut Self, field_name: span_const_i8, value: *const vector_String16) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_vector_String16::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_String16(this: *mut Self, field_name: span_const_i8, value: *const String16) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_String16::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_Binary(this: *mut Self, field_name: span_const_i8, value: *const Binary) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_Binary::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ConsoleMessage(this: *mut Self, field_name: span_const_i8, value: *const ConsoleMessage) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_ConsoleMessage::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_Location(this: *mut Self, field_name: span_const_i8, value: *const Location) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_Location::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ScriptPosition(this: *mut Self, field_name: span_const_i8, value: *const ScriptPosition) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_ScriptPosition::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_WasmDisassemblyChunk(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const WasmDisassemblyChunk,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_WasmDisassemblyChunk::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_DictionaryValue(this: *mut Self, field_name: span_const_i8, value: *const DictionaryValue) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_DictionaryValue::Serialize(value as *const Value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfile(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const SamplingHeapProfile,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_SamplingHeapProfile::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfileNode(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const SamplingHeapProfileNode,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_SamplingHeapProfileNode::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_Profile(this: *mut Self, field_name: span_const_i8, value: *const Profile) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_Profile::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_CallFrame(this: *mut Self, field_name: span_const_i8, value: *const CallFrame) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_CallFrame_3aef7::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_CustomPreview(this: *mut Self, field_name: span_const_i8, value: *const CustomPreview) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_CustomPreview::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_DeepSerializedValue(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const DeepSerializedValue,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_DeepSerializedValue::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ExceptionDetails(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const ExceptionDetails,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_ExceptionDetails::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ExecutionContextDescription(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const ExecutionContextDescription,
    ) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_ExecutionContextDescription::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ObjectPreview(this: *mut Self, field_name: span_const_i8, value: *const ObjectPreview) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_ObjectPreview::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_RemoteObject(this: *mut Self, field_name: span_const_i8, value: *const RemoteObject) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_RemoteObject::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_StackTrace(this: *mut Self, field_name: span_const_i8, value: *const StackTrace) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_StackTrace::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_StackTraceId(this: *mut Self, field_name: span_const_i8, value: *const StackTraceId) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_StackTraceId::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_Value(this: *mut Self, field_name: span_const_i8, value: *const Value) {
        EncodeString8(
            span_const_u8::new_const_u8_ptr(field_name.data() as *const u8, field_name.size()),
            (*this).bytes_,
        );
        ProtocolTypeTraits_Value::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_bool_optional_bool_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const optional_bool,
    ) {
        if !(*value).base.base.base.base.base.has_value() {
            return;
        }
        Self::AddField_bool(this, field_name, optional_bool::value_const(value));
    }

    #[inline]
    pub unsafe fn AddField_i32_optional_i32_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const optional_i32,
    ) {
        if !(*value).base.base.base.base.base.__Cr_has_value_const_aec2f() {
            return;
        }
        Self::AddField_i32(this, field_name, optional_i32::value_const(value));
    }

    #[inline]
    pub unsafe fn AddField_String16_optional_String16_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const optional_String16,
    ) {
        if !__optional_storage_base_String16::has_value(&raw const (*value).base.base.base.base.base) {
            return;
        }
        Self::AddField_String16(this, field_name, optional_String16::value_const(value));
    }

    #[inline]
    pub unsafe fn AddField_Binary_optional_Binary_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: *const optional_Binary,
    ) {
        if !__optional_storage_base_Binary::has_value(&raw const (*value).base.base.base.base.base) {
            return;
        }
        Self::AddField_Binary(this, field_name, optional_Binary::value(value));
    }

    #[inline]
    pub unsafe fn AddField_vector_i32_unique_ptr_vector_i32_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_i32,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_i32(this, field_name, value.op_deref_vector_i32_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_BreakLocation_unique_ptr_vector_unique_ptr_BreakLocation_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_BreakLocation,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_BreakLocation(this, field_name, value.op_deref_e789());
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_unique_ptr_vector_unique_ptr_Call_7c5d7(
        this: *mut Self,
        field_name: span_const_i8,
        value: __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_362f1(
            this,
            field_name,
            value.op_deref_cea1(),
        );
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_DebugSymbols_unique_ptr_vector_unique_ptr_DebugSymbols_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_DebugSymbols,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_DebugSymbols(this, field_name, value.op_deref_72f0());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Location_unique_ptr_vector_unique_ptr_Location_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_Location,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_Location(this, field_name, value.op_deref_vector_unique_ptr_Location_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_c52b(this: *mut Self, field_name: span_const_i8, value: unique_ptr_4769) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_f508(this, field_name, value.op_deref_dd79());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Scope_unique_ptr_vector_unique_ptr_Scope_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_Scope,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_Scope(this, field_name, value.op_deref_vector_unique_ptr_Scope_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_SearchMatch_unique_ptr_vector_unique_ptr_SearchMatch_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_SearchMatch,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_SearchMatch(this, field_name, value.op_deref_3382());
    }

    #[inline]
    pub unsafe fn AddField_644b(this: *mut Self, field_name: span_const_i8, value: unique_ptr_13db) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_f0c2(this, field_name, value.op_deref_11d8());
    }

    #[inline]
    pub unsafe fn AddField_5022(this: *mut Self, field_name: span_const_i8, value: unique_ptr_c51f) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_606a(this, field_name, value.op_deref_9e6b());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_CoverageRange_unique_ptr_vector_unique_ptr_CoverageRange_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_CoverageRange,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_CoverageRange(this, field_name, value.op_deref_15a4());
    }

    #[inline]
    pub unsafe fn AddField_7608(this: *mut Self, field_name: span_const_i8, value: unique_ptr_d8fe) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_fc8f(this, field_name, value.op_deref_346c());
    }

    #[inline]
    pub unsafe fn AddField_7202(this: *mut Self, field_name: span_const_i8, value: unique_ptr_61b4) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_e400(this, field_name, value.op_deref_eb9a());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ProfileNode_unique_ptr_vector_unique_ptr_ProfileNode_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_ProfileNode,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_ProfileNode(this, field_name, value.op_deref_97fe());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ScriptCoverage_unique_ptr_vector_unique_ptr_ScriptCoverage_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_ScriptCoverage,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_ScriptCoverage(this, field_name, value.op_deref_41c4());
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_unique_ptr_vector_unique_ptr_Call_29f0d(
        this: *mut Self,
        field_name: span_const_i8,
        value: __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_30e06(
            this,
            field_name,
            value.op_deref_9350(),
        );
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_EntryPreview_unique_ptr_vector_unique_ptr_EntryPreview_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_EntryPreview,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_EntryPreview(this, field_name, value.op_deref_d462());
    }

    #[inline]
    pub unsafe fn AddField_a7cd(this: *mut Self, field_name: span_const_i8, value: unique_ptr_f3a3) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_4d15(this, field_name, value.op_deref_a778());
    }

    #[inline]
    pub unsafe fn AddField_3fc1(this: *mut Self, field_name: span_const_i8, value: unique_ptr_51e9) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_7a60(this, field_name, value.op_deref_f8f4());
    }

    #[inline]
    pub unsafe fn AddField_44ca(this: *mut Self, field_name: span_const_i8, value: unique_ptr_37ce) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_dc6f(this, field_name, value.op_deref_3a03());
    }

    #[inline]
    pub unsafe fn AddField_7562(this: *mut Self, field_name: span_const_i8, value: unique_ptr_1129) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_83c4(this, field_name, value.op_deref_811a());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_RemoteObject_unique_ptr_vector_unique_ptr_RemoteObject_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_RemoteObject,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_RemoteObject(this, field_name, value.op_deref_efe1());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Domain_unique_ptr_vector_unique_ptr_Domain_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_unique_ptr_Domain,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_Domain(this, field_name, value.op_deref_vector_unique_ptr_Domain_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_vector_String16_unique_ptr_vector_String16_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_vector_String16,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_String16(this, field_name, value.op_deref_vector_String16_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_ConsoleMessage_unique_ptr_ConsoleMessage_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_ConsoleMessage,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ConsoleMessage(this, field_name, value.op_deref_ConsoleMessage_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_Location_unique_ptr_Location_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_Location,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_Location(this, field_name, value.op_deref_Location_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_ScriptPosition_unique_ptr_ScriptPosition_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_ScriptPosition,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ScriptPosition(this, field_name, value.op_deref_ScriptPosition_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_WasmDisassemblyChunk_unique_ptr_WasmDisassemblyChunk_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_WasmDisassemblyChunk,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_WasmDisassemblyChunk(this, field_name, value.op_deref_WasmDisassemblyChunk_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_DictionaryValue_unique_ptr_DictionaryValue_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_DictionaryValue,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_DictionaryValue(this, field_name, value.op_deref_DictionaryValue_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfile_unique_ptr_SamplingHeapProfile_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_SamplingHeapProfile,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_SamplingHeapProfile(this, field_name, value.op_deref_SamplingHeapProfile_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfileNode_unique_ptr_SamplingHeapProfileNode_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_SamplingHeapProfileNode,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_SamplingHeapProfileNode(this, field_name, value.op_deref_SamplingHeapProfileNode_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_Profile_unique_ptr_Profile_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_Profile,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_Profile(this, field_name, value.op_deref_Profile_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_CallFrame_unique_ptr_CallFrame_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: __Cr_unique_ptr_CallFrame_2b440,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_CallFrame(this, field_name, value.op_deref_CallFrame_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_CustomPreview_unique_ptr_CustomPreview_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_CustomPreview,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_CustomPreview(this, field_name, value.op_deref_CustomPreview_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_DeepSerializedValue_unique_ptr_DeepSerializedValue_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: __Cr_unique_ptr_DeepSerializedValue_2f7ec,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_DeepSerializedValue(this, field_name, value.op_deref_DeepSerializedValue_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_ExceptionDetails_unique_ptr_ExceptionDetails_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_ExceptionDetails,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ExceptionDetails(this, field_name, value.op_deref_ExceptionDetails_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_ExecutionContextDescription_unique_ptr_ExecutionContextDescription_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_ExecutionContextDescription,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ExecutionContextDescription(this, field_name, value.op_deref_6225());
    }

    #[inline]
    pub unsafe fn AddField_ObjectPreview_unique_ptr_ObjectPreview_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_ObjectPreview,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ObjectPreview(this, field_name, value.op_deref_ObjectPreview_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_RemoteObject_unique_ptr_RemoteObject_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_RemoteObject(this, field_name, value.op_deref_RemoteObject_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_StackTrace_unique_ptr_StackTrace_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: __Cr_unique_ptr_StackTrace_d8333,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_StackTrace(this, field_name, value.op_deref_StackTrace_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_StackTraceId_unique_ptr_StackTraceId_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: __Cr_unique_ptr_StackTraceId_8b5b0,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_StackTraceId(this, field_name, value.op_deref_StackTraceId_ptr_0());
    }

    #[inline]
    pub unsafe fn AddField_Value_unique_ptr_Value_ref(
        this: *mut Self,
        field_name: span_const_i8,
        value: unique_ptr_Value,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_Value(this, field_name, value.op_deref_Value_ptr_0());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSerializer {
    pub owned_bytes_: vector_u8,
    pub serializer_: ContainerSerializer,
}

impl rt::Destroy for ObjectSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectSerializer) { ObjectSerializer::dtor(this) }
}

impl ObjectSerializer {
    #[inline]
    pub unsafe fn AddField_f64(this: *mut Self, name: span_const_i8, field: *const f64) {
        ContainerSerializer::AddField_f64(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_i32(this: *mut Self, name: span_const_i8, field: *const i32) {
        ContainerSerializer::AddField_i32(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_bool(this: *mut Self, name: span_const_i8, field: *const optional_bool) {
        ContainerSerializer::AddField_bool_optional_bool_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_i32(this: *mut Self, name: span_const_i8, field: *const optional_i32) {
        ContainerSerializer::AddField_i32_optional_i32_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_String16(this: *mut Self, name: span_const_i8, field: *const optional_String16) {
        ContainerSerializer::AddField_String16_optional_String16_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_Binary(this: *mut Self, name: span_const_i8, field: *const optional_Binary) {
        ContainerSerializer::AddField_Binary_optional_Binary_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_vector_i32(this: *mut Self, name: span_const_i8, field: unique_ptr_vector_i32) {
        ContainerSerializer::AddField_vector_i32_unique_ptr_vector_i32_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_86eb(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_vector_unique_ptr_BreakLocation,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_BreakLocation_unique_ptr_vector_unique_ptr_BreakLocation_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_c5ef(
        this: *mut Self,
        name: span_const_i8,
        field: __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
    ) {
        ContainerSerializer::v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_unique_ptr_vector_unique_ptr_Call_7c5d7(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_2fa0(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_vector_unique_ptr_DebugSymbols,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_DebugSymbols_unique_ptr_vector_unique_ptr_DebugSymbols_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_3bb4(this: *mut Self, name: span_const_i8, field: unique_ptr_vector_unique_ptr_Location) {
        ContainerSerializer::AddField_vector_unique_ptr_Location_unique_ptr_vector_unique_ptr_Location_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_54c4(this: *mut Self, name: span_const_i8, field: unique_ptr_4769) {
        ContainerSerializer::AddField_c52b(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_817e(this: *mut Self, name: span_const_i8, field: unique_ptr_vector_unique_ptr_SearchMatch) {
        ContainerSerializer::AddField_vector_unique_ptr_SearchMatch_unique_ptr_vector_unique_ptr_SearchMatch_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_a764(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_vector_unique_ptr_ScriptCoverage,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_ScriptCoverage_unique_ptr_vector_unique_ptr_ScriptCoverage_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_62e8(this: *mut Self, name: span_const_i8, field: unique_ptr_f3a3) {
        ContainerSerializer::AddField_a7cd(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_3391(this: *mut Self, name: span_const_i8, field: unique_ptr_51e9) {
        ContainerSerializer::AddField_3fc1(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_7a6f(this: *mut Self, name: span_const_i8, field: unique_ptr_37ce) {
        ContainerSerializer::AddField_44ca(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_ec65(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_vector_unique_ptr_RemoteObject,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_RemoteObject_unique_ptr_vector_unique_ptr_RemoteObject_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_2776(this: *mut Self, name: span_const_i8, field: unique_ptr_vector_unique_ptr_Domain) {
        ContainerSerializer::AddField_vector_unique_ptr_Domain_unique_ptr_vector_unique_ptr_Domain_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_vector_String16(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_vector_String16,
    ) {
        ContainerSerializer::AddField_vector_String16_unique_ptr_vector_String16_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_ConsoleMessage(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_ConsoleMessage,
    ) {
        ContainerSerializer::AddField_ConsoleMessage_unique_ptr_ConsoleMessage_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_Location(this: *mut Self, name: span_const_i8, field: unique_ptr_Location) {
        ContainerSerializer::AddField_Location_unique_ptr_Location_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_WasmDisassemblyChunk(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_WasmDisassemblyChunk,
    ) {
        ContainerSerializer::AddField_WasmDisassemblyChunk_unique_ptr_WasmDisassemblyChunk_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_DictionaryValue(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_DictionaryValue,
    ) {
        ContainerSerializer::AddField_DictionaryValue_unique_ptr_DictionaryValue_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_SamplingHeapProfile(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_SamplingHeapProfile,
    ) {
        ContainerSerializer::AddField_SamplingHeapProfile_unique_ptr_SamplingHeapProfile_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_Profile(this: *mut Self, name: span_const_i8, field: unique_ptr_Profile) {
        ContainerSerializer::AddField_Profile_unique_ptr_Profile_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_ExceptionDetails(
        this: *mut Self,
        name: span_const_i8,
        field: unique_ptr_ExceptionDetails,
    ) {
        ContainerSerializer::AddField_ExceptionDetails_unique_ptr_ExceptionDetails_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_8d47(this: *mut Self, name: span_const_i8, field: unique_ptr_ExecutionContextDescription) {
        ContainerSerializer::AddField_ExecutionContextDescription_unique_ptr_ExecutionContextDescription_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_RemoteObject(
        this: *mut Self,
        name: span_const_i8,
        field: __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_StackTrace(
        this: *mut Self,
        name: span_const_i8,
        field: __Cr_unique_ptr_StackTrace_d8333,
    ) {
        ContainerSerializer::AddField_StackTrace_unique_ptr_StackTrace_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_StackTraceId(
        this: *mut Self,
        name: span_const_i8,
        field: __Cr_unique_ptr_StackTraceId_8b5b0,
    ) {
        ContainerSerializer::AddField_StackTraceId_unique_ptr_StackTraceId_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_String16(this: *mut Self, name: span_const_i8, field: *const String16) {
        ContainerSerializer::AddField_String16(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_Binary(this: *mut Self, name: span_const_i8, field: *const Binary) {
        ContainerSerializer::AddField_Binary(&raw mut (*this).serializer_, name, field);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerDescriptor {
    pub fields_: *const DeserializerDescriptor_Field,
    pub field_count_: usize,
    pub mandatory_field_mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerDescriptor_Field {
    pub name: span_const_i8,
    pub is_optional: bool,
    pub deserializer: Option<unsafe fn(*mut DeserializerState, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_BreakLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_c726d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_DebugSymbols {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_Location {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_LocationRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_9462 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_Scope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_ScriptPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_SearchMatch {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_f013 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_bbe1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_CoverageRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_1659 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_0b75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_ProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_ScriptCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_CallArgument {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_08fba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_EntryPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_93a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ffa3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_98d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_06b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_RemoteObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_unique_ptr_Domain {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_vector_String16 {
    pub _empty: u8,
}

impl ProtocolTypeTraits_vector_i32 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_i32) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_i32::emplace_back(value);
            if !ProtocolTypeTraits_i32::Deserialize(state, vector_i32::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_LocationRange {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_LocationRange) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_LocationRange::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_LocationRange::Deserialize(
                state,
                vector_unique_ptr_LocationRange::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_Scope {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_Scope) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_Scope::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_Scope::Deserialize(state, vector_unique_ptr_Scope::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_ScriptPosition {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_ScriptPosition) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_ScriptPosition::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_ScriptPosition::Deserialize(
                state,
                vector_unique_ptr_ScriptPosition::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_f013 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_002f) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_002f::emplace_back(value);
            if !ProtocolTypeTraits_303f::Deserialize(state, vector_002f::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_bbe1 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_c41a) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_c41a::emplace_back(value);
            if !ProtocolTypeTraits_b07c::Deserialize(state, vector_c41a::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_CoverageRange) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_CoverageRange::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_CoverageRange::Deserialize(
                state,
                vector_unique_ptr_CoverageRange::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_1659 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_FunctionCoverage) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_FunctionCoverage::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_FunctionCoverage::Deserialize(
                state,
                vector_unique_ptr_FunctionCoverage::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_0b75 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_PositionTickInfo) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_PositionTickInfo::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_PositionTickInfo::Deserialize(
                state,
                vector_unique_ptr_PositionTickInfo::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_ProfileNode) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_ProfileNode::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_ProfileNode::Deserialize(
                state,
                vector_unique_ptr_ProfileNode::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_CallArgument {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_CallArgument) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_CallArgument::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_CallArgument::Deserialize(
                state,
                vector_unique_ptr_CallArgument::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_08fba {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut __Cr_vector_unique_ptr_CallFrame_bff3d,
    ) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            __Cr_vector_unique_ptr_CallFrame_bff3d::emplace_back(value);
            if !v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_0e5b0::Deserialize(
                state,
                __Cr_vector_unique_ptr_CallFrame_bff3d::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_EntryPreview) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_EntryPreview::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_EntryPreview::Deserialize(
                state,
                vector_unique_ptr_EntryPreview::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_06b0 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_unique_ptr_PropertyPreview) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_unique_ptr_PropertyPreview::emplace_back(value);
            if !ProtocolTypeTraits_unique_ptr_PropertyPreview::Deserialize(
                state,
                vector_unique_ptr_PropertyPreview::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_String16 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut vector_String16) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::ENVELOPE {
            CBORTokenizer::EnterEnvelope(tokenizer);
        }
        if CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::ARRAY_START {
            DeserializerState::RegisterError(state, error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::Next(tokenizer);
        while CBORTokenizer::TokenTag(tokenizer) != cbor_token_tag::STOP {
            vector_String16::emplace_back(value);
            if !ProtocolTypeTraits_String16::Deserialize(state, vector_String16::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraits_vector_i32 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_i32, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_i32::begin_const(value).__i_, vector_i32::end_const(value).__i_) {
            ProtocolTypeTraits_i32::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_BreakLocation {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_BreakLocation, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_BreakLocation::begin(value).__i_,
            vector_unique_ptr_BreakLocation::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_BreakLocation::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_c726d {
    #[inline]
    pub unsafe fn Serialize(value: *const __Cr_vector_unique_ptr_CallFrame_38dbf, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_CallFrame_38dbf::begin(value).__i_,
            __Cr_vector_unique_ptr_CallFrame_38dbf::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_5fef7::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_DebugSymbols {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_DebugSymbols, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_DebugSymbols::begin(value).__i_,
            vector_unique_ptr_DebugSymbols::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_DebugSymbols::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_Location {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_Location, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in
            rt::each(vector_unique_ptr_Location::begin(value).__i_, vector_unique_ptr_Location::end_const(value).__i_)
        {
            ProtocolTypeTraits_unique_ptr_Location::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_9462 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_ResolvedBreakpoint, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_ResolvedBreakpoint::begin(value).__i_,
            vector_unique_ptr_ResolvedBreakpoint::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_ResolvedBreakpoint::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_Scope {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_Scope, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_unique_ptr_Scope::begin(value).__i_, vector_unique_ptr_Scope::end_const(value).__i_)
        {
            ProtocolTypeTraits_unique_ptr_Scope::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_SearchMatch {
    #[inline]
    pub unsafe fn Serialize(value: *const __Cr_vector_unique_ptr_SearchMatch_c7530, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_SearchMatch_c7530::begin(value).__i_,
            __Cr_vector_unique_ptr_SearchMatch_c7530::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_SearchMatch::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_f013 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_002f, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_002f::begin(value).__i_, vector_002f::end_const(value).__i_) {
            ProtocolTypeTraits_303f::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_bbe1 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_c41a, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_c41a::begin(value).__i_, vector_c41a::end_const(value).__i_) {
            ProtocolTypeTraits_b07c::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_CoverageRange, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_CoverageRange::begin(value).__i_,
            vector_unique_ptr_CoverageRange::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_CoverageRange::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_1659 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_FunctionCoverage, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_FunctionCoverage::begin(value).__i_,
            vector_unique_ptr_FunctionCoverage::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_FunctionCoverage::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_0b75 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_PositionTickInfo, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_PositionTickInfo::begin(value).__i_,
            vector_unique_ptr_PositionTickInfo::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_PositionTickInfo::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_ProfileNode, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_ProfileNode::begin(value).__i_,
            vector_unique_ptr_ProfileNode::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_ProfileNode::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_ScriptCoverage {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_ScriptCoverage, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_ScriptCoverage::begin(value).__i_,
            vector_unique_ptr_ScriptCoverage::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_ScriptCoverage::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_08fba {
    #[inline]
    pub unsafe fn Serialize(value: *const __Cr_vector_unique_ptr_CallFrame_bff3d, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_CallFrame_bff3d::begin(value).__i_,
            __Cr_vector_unique_ptr_CallFrame_bff3d::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_0e5b0::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_EntryPreview, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_EntryPreview::begin(value).__i_,
            vector_unique_ptr_EntryPreview::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_EntryPreview::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_93a0 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_db6f, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_db6f::begin(value).__i_, vector_db6f::end_const(value).__i_) {
            ProtocolTypeTraits_8100::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_ffa3 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_0004, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_0004::begin(value).__i_, vector_0004::end_const(value).__i_) {
            ProtocolTypeTraits_892f::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_98d6 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_PropertyDescriptor, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_PropertyDescriptor::begin(value).__i_,
            vector_unique_ptr_PropertyDescriptor::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_PropertyDescriptor::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_06b0 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_PropertyPreview, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_PropertyPreview::begin_const(value).__i_,
            vector_unique_ptr_PropertyPreview::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_PropertyPreview::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_RemoteObject {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_unique_ptr_RemoteObject, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_RemoteObject::begin(value).__i_,
            vector_unique_ptr_RemoteObject::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_RemoteObject::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_unique_ptr_Domain {
    #[inline]
    pub unsafe fn Serialize(value: *const __Cr_vector_unique_ptr_Domain_d7375, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_Domain_d7375::begin(value).__i_,
            __Cr_vector_unique_ptr_Domain_d7375::end_const(value).__i_,
        ) {
            ProtocolTypeTraits_unique_ptr_Domain::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

impl ProtocolTypeTraits_vector_String16 {
    #[inline]
    pub unsafe fn Serialize(value: *const vector_String16, bytes: *mut vector_u8) {
        let mut container_serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_String16::begin_const(value).__i_, vector_String16::end_const(value).__i_) {
            ProtocolTypeTraits_String16::Serialize(item, bytes);
        }
        ContainerSerializer::EncodeStop(&raw mut container_serializer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_70c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_97b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_8dc4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_894b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_797c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_d451 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_d984 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_a7bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_4ec2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_5c59 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_89a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_b189 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_3e26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_vector_String16 {
    pub _empty: u8,
}

impl ProtocolTypeTraits_unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_vector_i32) -> bool {
        let mut res = make_unique_vector_i32_0();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_i32::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_i32::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_70c1 {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_LocationRange,
    ) -> bool {
        let mut res = make_unique_0b4d();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_unique_ptr_LocationRange::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_LocationRange::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_97b7 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_vector_unique_ptr_Scope) -> bool {
        let mut res = make_unique_vector_unique_ptr_Scope_0();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_unique_ptr_Scope::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_Scope::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_8dc4 {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_ScriptPosition,
    ) -> bool {
        let mut res = make_unique_cebf();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_unique_ptr_ScriptPosition::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_ScriptPosition::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_894b {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_13db) -> bool {
        let mut res = make_unique_2125();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_f013::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_13db::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_797c {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_c51f) -> bool {
        let mut res = make_unique_04b1();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_bbe1::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_c51f::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_d451 {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_CoverageRange,
    ) -> bool {
        let mut res = make_unique_712d();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_unique_ptr_CoverageRange::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_CoverageRange::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_d984 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_d8fe) -> bool {
        let mut res = make_unique_64bf();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_1659::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_d8fe::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_a7bc {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_61b4) -> bool {
        let mut res = make_unique_0dfa();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_0b75::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_61b4::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_4ec2 {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_ProfileNode,
    ) -> bool {
        let mut res = make_unique_vector_unique_ptr_ProfileNode_0();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_unique_ptr_ProfileNode::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_ProfileNode::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_5c59 {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_CallArgument,
    ) -> bool {
        let mut res = make_unique_vector_unique_ptr_CallArgument_0();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_unique_ptr_CallArgument::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_CallArgument::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_89a2 {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    ) -> bool {
        let mut res = __Cr_make_unique_vector_unique_ptr_CallFrame_0_712_275ff();
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_vector_unique_ptr_CallFrame_08fba::Deserialize(state, res.get()) {
            return false;
        }
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_b189 {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_EntryPreview,
    ) -> bool {
        let mut res = make_unique_vector_unique_ptr_EntryPreview_0();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_unique_ptr_EntryPreview::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_EntryPreview::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_3e26 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_1129) -> bool {
        let mut res = make_unique_8418();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_06b0::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_1129::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_vector_String16 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_vector_String16) -> bool {
        let mut res = make_unique_vector_String16_0();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_vector_String16::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_String16::op_assign(value, &raw mut res);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMessage_vtable {
    pub AppendSerialized: unsafe fn(*const DeferredMessage, *mut vector_u8),
    pub destroy: unsafe fn(*mut DeferredMessage),
    pub delete: unsafe fn(*mut DeferredMessage),
    pub MakeDeserializer: unsafe fn(*mut DeserializerState, *const DeferredMessage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMessage {
    pub base: Serializable,
}

pub static DeferredMessage_VTABLE: rt::Const<(rt::VTable<DeferredMessage_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredMessage_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: DeferredMessage::dtor,
        delete: |p0| unsafe {
            DeferredMessage::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        MakeDeserializer: |p0, p1| rt::pure_virtual(),
    },
},));

impl DeferredMessage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const DeferredMessage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_DeferredMessage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_DeferredMessage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_optional_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_optional_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_optional_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_optional_String16 {
    pub _empty: u8,
}

impl ProtocolTypeTraits_optional_bool {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut optional_bool) -> bool {
        let mut res = false;
        if !ProtocolTypeTraits_bool::Deserialize(state, &raw mut res) {
            return false;
        }
        *value = optional_bool::new_bool_0(res);
        true
    }
}

impl ProtocolTypeTraits_optional_f64 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut optional_f64) -> bool {
        let mut res = 0.0f64;
        if !ProtocolTypeTraits_f64::Deserialize(state, &raw mut res) {
            return false;
        }
        optional_f64::__Cr_op_assign_optional_f64_ref_2bd84(value, &mut optional_f64::new_f64_0(res));
        true
    }
}

impl ProtocolTypeTraits_optional_i32 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut optional_i32) -> bool {
        let mut res: i32 = 0;
        if !ProtocolTypeTraits_i32::Deserialize(state, &raw mut res) {
            return false;
        }
        optional_i32::op_assign_optional_i32_ref(value, &mut optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(res));
        true
    }
}

impl ProtocolTypeTraits_optional_String16 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut optional_String16) -> bool {
        let mut res = rt::room!(String16);
        String16::ctor(&raw mut res);
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_String16::Deserialize(state, &raw mut res) {
            return false;
        }
        optional_String16::op_assign_String16_0(value, &raw mut res);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_continueToLocationParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_disassembleWasmModuleParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_enableParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_evaluateOnCallFrameParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getPossibleBreakpointsParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getScriptSourceParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getStackTraceParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getWasmBytecodeParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_nextWasmDisassemblyChunkParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_pauseOnAsyncCallParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_removeBreakpointParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_restartFrameParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_resumeParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_searchInContentParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setAsyncCallStackDepthParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_60eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setBlackboxPatternsParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setBlackboxedRangesParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setBreakpointByUrlParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_25d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setBreakpointParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setBreakpointsActiveParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_0f86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setPauseOnExceptionsParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setReturnValueParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setScriptSourceParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setSkipAllPausesParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setVariableValueParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_stepIntoParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_stepOverParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_Location {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_LocationRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_Scope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_ScriptPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_SearchMatch {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_addInspectedHeapObjectParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getHeapObjectIdParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getObjectByHeapObjectIdParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_startSamplingParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_startTrackingHeapObjectsParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_stopTrackingHeapObjectsParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_takeHeapSnapshotParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_SamplingHeapProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_SamplingHeapProfileSample {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_setSamplingIntervalParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_startPreciseCoverageParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_CoverageRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_FunctionCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_PositionTickInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_ProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_addBindingParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_awaitPromiseParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_callFunctionOnParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_compileScriptParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_evaluateParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getExceptionDetailsParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_getPropertiesParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_globalLexicalScopeNamesParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_queryObjectsParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_releaseObjectGroupParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_releaseObjectParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_removeBindingParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_runScriptParams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_4ace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_6799 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_CallArgument {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_CallFrame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_CustomPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_DeepSerializedValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_EntryPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_ObjectPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_PropertyPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_RemoteObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_SerializationOptions {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_StackTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_StackTraceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject_Domain {
    pub _empty: u8,
}

impl DeserializableProtocolObject_Location {
    #[inline]
    pub unsafe fn ReadFrom(bytes: *mut vector_u8) -> StatusOr_unique_ptr_Location {
        rt::large!(state, DeserializerState);
        DeserializerState::ctor(state, &mut rt::scoped(vector_u8::new_vector_u8_ref(bytes)).0);
        let _state = rt::guard(state);
        {
            let mut res = Self::Deserialize(state);
            let _res = rt::guard(&raw mut res);
            if res.to_bool() {
                return StatusOr_unique_ptr_Location::new_unique_ptr_Location_ref(&raw mut res);
            }
        }
        StatusOr_unique_ptr_Location::new(DeserializerState::status(state))
    }
}

impl DeserializableProtocolObject_PropertyPreview {
    #[inline]
    pub unsafe fn ReadFrom(bytes: *mut vector_u8) -> StatusOr_unique_ptr_PropertyPreview {
        rt::large!(state, DeserializerState);
        DeserializerState::ctor(state, &mut rt::scoped(vector_u8::new_vector_u8_ref(bytes)).0);
        let _state = rt::guard(state);
        {
            let mut res = Self::Deserialize(state);
            let _res = rt::guard(&raw mut res);
            if res.to_bool() {
                return StatusOr_unique_ptr_PropertyPreview::new_unique_ptr_PropertyPreview_ref(&raw mut res);
            }
        }
        StatusOr_unique_ptr_PropertyPreview::new(DeserializerState::status(state))
    }
}

impl DeserializableProtocolObject_SearchMatch {
    // Short-hand for legacy clients. This would swallow any errors, consider
    // using ReadFrom.
    #[inline]
    pub unsafe fn FromBinary(bytes: *const u8, size: usize) -> __Cr_unique_ptr_SearchMatch_f5056 {
        let p_1 = rt::operator_new(size_of::<SearchMatch>()) as *mut SearchMatch;
        SearchMatch::ctor(p_1);
        let mut value = __Cr_unique_ptr_SearchMatch_f5056::new_default_delete_SearchMatch_0(p_1);
        let _value = rt::guard(&raw mut value);
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() = DeferredMessage::FromSpan(span_const_u8::new_const_u8_ptr(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign_bool(ignore_.p(), &Self::Deserialize(deserializer, value.get()));
        _value.forget();
        value
    }
}

impl DeserializableProtocolObject_RemoteObject {
    #[inline]
    pub unsafe fn FromBinary(bytes: *const u8, size: usize) -> __Cr_unique_ptr_RemoteObject_46b3c {
        let p_1 = rt::operator_new(size_of::<RemoteObject>()) as *mut RemoteObject;
        RemoteObject::ctor(p_1);
        let mut value = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0_RemoteObject_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() = DeferredMessage::FromSpan(span_const_u8::new_const_u8_ptr(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign_bool(ignore_.p(), &Self::Deserialize_RemoteObject_ptr(deserializer, value.get()));
        _value.forget();
        value
    }
}

impl DeserializableProtocolObject_StackTrace {
    #[inline]
    pub unsafe fn FromBinary(bytes: *const u8, size: usize) -> __Cr_unique_ptr_StackTrace_d8333 {
        let mut value = __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0_StackTrace_ptr(rt::new_at(
            rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
            StackTrace::new(),
        ));
        let _value = rt::guard(&raw mut value);
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() = DeferredMessage::FromSpan(span_const_u8::new_const_u8_ptr(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign_bool(ignore_.p(), &Self::Deserialize_StackTrace_ptr(deserializer, value.get()));
        _value.forget();
        value
    }
}

impl DeserializableProtocolObject_StackTraceId {
    #[inline]
    pub unsafe fn FromBinary(bytes: *const u8, size: usize) -> __Cr_unique_ptr_StackTraceId_8b5b0 {
        let p_1 = rt::operator_new(size_of::<StackTraceId>()) as *mut StackTraceId;
        StackTraceId::ctor(p_1);
        let mut value = __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0_StackTraceId_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() = DeferredMessage::FromSpan(span_const_u8::new_const_u8_ptr(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign_bool(ignore_.p(), &Self::Deserialize_StackTraceId_ptr(deserializer, value.get()));
        _value.forget();
        value
    }
}

impl DeserializableProtocolObject_Domain {
    #[inline]
    pub unsafe fn FromBinary(bytes: *const u8, size: usize) -> __Cr_unique_ptr_Domain_886c1 {
        let p_1 = rt::operator_new(size_of::<Domain>()) as *mut Domain;
        Domain::ctor(p_1);
        let mut value = __Cr_unique_ptr_Domain_886c1::new_default_delete_Domain_0(p_1);
        let _value = rt::guard(&raw mut value);
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() = DeferredMessage::FromSpan(span_const_u8::new_const_u8_ptr(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign_bool(ignore_.p(), &Self::Deserialize(deserializer, value.get()));
        _value.forget();
        value
    }
}

impl DeserializableProtocolObject_continueToLocationParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut continueToLocationParams) -> bool {
        DeserializerDescriptor::Deserialize(
            continueToLocationParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_disassembleWasmModuleParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut disassembleWasmModuleParams) -> bool {
        DeserializerDescriptor::Deserialize(
            disassembleWasmModuleParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_enableParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut enableParams) -> bool {
        DeserializerDescriptor::Deserialize(enableParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_evaluateOnCallFrameParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut evaluateOnCallFrameParams) -> bool {
        DeserializerDescriptor::Deserialize(
            evaluateOnCallFrameParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_getPossibleBreakpointsParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getPossibleBreakpointsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getPossibleBreakpointsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_getScriptSourceParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getScriptSourceParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getScriptSourceParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_getStackTraceParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getStackTraceParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getStackTraceParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_getWasmBytecodeParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getWasmBytecodeParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getWasmBytecodeParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_nextWasmDisassemblyChunkParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut nextWasmDisassemblyChunkParams) -> bool {
        DeserializerDescriptor::Deserialize(
            nextWasmDisassemblyChunkParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_pauseOnAsyncCallParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut pauseOnAsyncCallParams) -> bool {
        DeserializerDescriptor::Deserialize(
            pauseOnAsyncCallParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_removeBreakpointParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut removeBreakpointParams) -> bool {
        DeserializerDescriptor::Deserialize(
            removeBreakpointParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_restartFrameParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut restartFrameParams) -> bool {
        DeserializerDescriptor::Deserialize(
            restartFrameParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_resumeParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut resumeParams) -> bool {
        DeserializerDescriptor::Deserialize(resumeParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_searchInContentParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut searchInContentParams) -> bool {
        DeserializerDescriptor::Deserialize(
            searchInContentParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setAsyncCallStackDepthParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setAsyncCallStackDepthParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setAsyncCallStackDepthParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_60eb {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setBlackboxExecutionContextsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setBlackboxExecutionContextsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setBlackboxPatternsParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setBlackboxPatternsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setBlackboxPatternsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setBlackboxedRangesParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setBlackboxedRangesParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setBlackboxedRangesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setBreakpointByUrlParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setBreakpointByUrlParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointByUrlParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_25d6 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setBreakpointOnFunctionCallParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointOnFunctionCallParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setBreakpointParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setBreakpointParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setBreakpointsActiveParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setBreakpointsActiveParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointsActiveParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_0f86 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setInstrumentationBreakpointParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setInstrumentationBreakpointParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setPauseOnExceptionsParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setPauseOnExceptionsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setPauseOnExceptionsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setReturnValueParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setReturnValueParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setReturnValueParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setScriptSourceParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setScriptSourceParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setScriptSourceParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setSkipAllPausesParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setSkipAllPausesParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setSkipAllPausesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setVariableValueParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setVariableValueParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setVariableValueParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_stepIntoParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut stepIntoParams) -> bool {
        DeserializerDescriptor::Deserialize(stepIntoParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_stepOverParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut stepOverParams) -> bool {
        DeserializerDescriptor::Deserialize(stepOverParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_Location {
    #[inline]
    pub unsafe fn Deserialize_Location_ptr(state: *mut DeserializerState, value: *mut Location) -> bool {
        DeserializerDescriptor::Deserialize(Location::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_LocationRange {
    #[inline]
    pub unsafe fn Deserialize_LocationRange_ptr(state: *mut DeserializerState, value: *mut LocationRange) -> bool {
        DeserializerDescriptor::Deserialize(LocationRange::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_Scope {
    #[inline]
    pub unsafe fn Deserialize_Scope_ptr(state: *mut DeserializerState, value: *mut Scope) -> bool {
        DeserializerDescriptor::Deserialize(Scope::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_ScriptPosition {
    #[inline]
    pub unsafe fn Deserialize_ScriptPosition_ptr(state: *mut DeserializerState, value: *mut ScriptPosition) -> bool {
        DeserializerDescriptor::Deserialize(ScriptPosition::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_SearchMatch {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut SearchMatch) -> bool {
        DeserializerDescriptor::Deserialize(SearchMatch::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_addInspectedHeapObjectParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut addInspectedHeapObjectParams) -> bool {
        DeserializerDescriptor::Deserialize(
            addInspectedHeapObjectParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_getHeapObjectIdParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getHeapObjectIdParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getHeapObjectIdParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_getObjectByHeapObjectIdParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getObjectByHeapObjectIdParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getObjectByHeapObjectIdParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_startSamplingParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut startSamplingParams) -> bool {
        DeserializerDescriptor::Deserialize(
            startSamplingParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_startTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut startTrackingHeapObjectsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            startTrackingHeapObjectsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_stopTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut stopTrackingHeapObjectsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            stopTrackingHeapObjectsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_takeHeapSnapshotParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut takeHeapSnapshotParams) -> bool {
        DeserializerDescriptor::Deserialize(
            takeHeapSnapshotParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn Deserialize_SamplingHeapProfileNode_ptr(
        state: *mut DeserializerState,
        value: *mut SamplingHeapProfileNode,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            SamplingHeapProfileNode::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn Deserialize_SamplingHeapProfileSample_ptr(
        state: *mut DeserializerState,
        value: *mut SamplingHeapProfileSample,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            SamplingHeapProfileSample::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_setSamplingIntervalParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setSamplingIntervalParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setSamplingIntervalParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_startPreciseCoverageParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut startPreciseCoverageParams) -> bool {
        DeserializerDescriptor::Deserialize(
            startPreciseCoverageParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_CoverageRange {
    #[inline]
    pub unsafe fn Deserialize_CoverageRange_ptr(state: *mut DeserializerState, value: *mut CoverageRange) -> bool {
        DeserializerDescriptor::Deserialize(CoverageRange::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_FunctionCoverage {
    #[inline]
    pub unsafe fn Deserialize_FunctionCoverage_ptr(
        state: *mut DeserializerState,
        value: *mut FunctionCoverage,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            FunctionCoverage::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_PositionTickInfo {
    #[inline]
    pub unsafe fn Deserialize_PositionTickInfo_ptr(
        state: *mut DeserializerState,
        value: *mut PositionTickInfo,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            PositionTickInfo::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_ProfileNode {
    #[inline]
    pub unsafe fn Deserialize_ProfileNode_ptr(state: *mut DeserializerState, value: *mut ProfileNode) -> bool {
        DeserializerDescriptor::Deserialize(ProfileNode::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_addBindingParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut addBindingParams) -> bool {
        DeserializerDescriptor::Deserialize(
            addBindingParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_awaitPromiseParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut awaitPromiseParams) -> bool {
        DeserializerDescriptor::Deserialize(
            awaitPromiseParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_callFunctionOnParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut callFunctionOnParams) -> bool {
        DeserializerDescriptor::Deserialize(
            callFunctionOnParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_compileScriptParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut compileScriptParams) -> bool {
        DeserializerDescriptor::Deserialize(
            compileScriptParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_evaluateParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut evaluateParams) -> bool {
        DeserializerDescriptor::Deserialize(evaluateParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_getExceptionDetailsParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getExceptionDetailsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getExceptionDetailsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_getPropertiesParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut getPropertiesParams) -> bool {
        DeserializerDescriptor::Deserialize(
            getPropertiesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_globalLexicalScopeNamesParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut globalLexicalScopeNamesParams) -> bool {
        DeserializerDescriptor::Deserialize(
            globalLexicalScopeNamesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_queryObjectsParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut queryObjectsParams) -> bool {
        DeserializerDescriptor::Deserialize(
            queryObjectsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_releaseObjectGroupParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut releaseObjectGroupParams) -> bool {
        DeserializerDescriptor::Deserialize(
            releaseObjectGroupParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_releaseObjectParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut releaseObjectParams) -> bool {
        DeserializerDescriptor::Deserialize(
            releaseObjectParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_removeBindingParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut removeBindingParams) -> bool {
        DeserializerDescriptor::Deserialize(
            removeBindingParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_runScriptParams {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut runScriptParams) -> bool {
        DeserializerDescriptor::Deserialize(runScriptParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_4ace {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut setCustomObjectFormatterEnabledParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setCustomObjectFormatterEnabledParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_6799 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut setMaxCallStackSizeToCaptureParams) -> bool {
        DeserializerDescriptor::Deserialize(
            setMaxCallStackSizeToCaptureParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_CallArgument {
    #[inline]
    pub unsafe fn Deserialize_CallArgument_ptr(state: *mut DeserializerState, value: *mut CallArgument) -> bool {
        DeserializerDescriptor::Deserialize(CallArgument::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_CallFrame {
    #[inline]
    pub unsafe fn Deserialize_CallFrame_ptr(state: *mut DeserializerState, value: *mut CallFrame) -> bool {
        DeserializerDescriptor::Deserialize(CallFrame::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_CustomPreview {
    #[inline]
    pub unsafe fn Deserialize_CustomPreview_ptr(state: *mut DeserializerState, value: *mut CustomPreview) -> bool {
        DeserializerDescriptor::Deserialize(CustomPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_DeepSerializedValue {
    #[inline]
    pub unsafe fn Deserialize_DeepSerializedValue_ptr(
        state: *mut DeserializerState,
        value: *mut DeepSerializedValue,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            DeepSerializedValue::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_EntryPreview {
    #[inline]
    pub unsafe fn Deserialize_EntryPreview_ptr(state: *mut DeserializerState, value: *mut EntryPreview) -> bool {
        DeserializerDescriptor::Deserialize(EntryPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_ObjectPreview {
    #[inline]
    pub unsafe fn Deserialize_ObjectPreview_ptr(state: *mut DeserializerState, value: *mut ObjectPreview) -> bool {
        DeserializerDescriptor::Deserialize(ObjectPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_PropertyPreview {
    #[inline]
    pub unsafe fn Deserialize_PropertyPreview_ptr(state: *mut DeserializerState, value: *mut PropertyPreview) -> bool {
        DeserializerDescriptor::Deserialize(PropertyPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_RemoteObject {
    #[inline]
    pub unsafe fn Deserialize_RemoteObject_ptr(state: *mut DeserializerState, value: *mut RemoteObject) -> bool {
        DeserializerDescriptor::Deserialize(RemoteObject::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_SerializationOptions {
    #[inline]
    pub unsafe fn Deserialize_SerializationOptions_ptr(
        state: *mut DeserializerState,
        value: *mut SerializationOptions,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            SerializationOptions::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject_StackTrace {
    #[inline]
    pub unsafe fn Deserialize_StackTrace_ptr(state: *mut DeserializerState, value: *mut StackTrace) -> bool {
        DeserializerDescriptor::Deserialize(StackTrace::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_StackTraceId {
    #[inline]
    pub unsafe fn Deserialize_StackTraceId_ptr(state: *mut DeserializerState, value: *mut StackTraceId) -> bool {
        DeserializerDescriptor::Deserialize(StackTraceId::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_Domain {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut Domain) -> bool {
        DeserializerDescriptor::Deserialize(Domain::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject_Location {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_Location {
        let p_1 = rt::operator_new(size_of::<Location>()) as *mut Location;
        Location::ctor(p_1);
        let mut value = unique_ptr_Location::new_default_delete_Location_0_Location_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_Location_ptr(state, value.get()) {
            return unique_ptr_Location::new(&raw mut value);
        }
        unique_ptr_Location::new_default_delete_Location_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_LocationRange {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_LocationRange {
        let p_1 = rt::operator_new(size_of::<LocationRange>()) as *mut LocationRange;
        LocationRange::ctor(p_1);
        let mut value = unique_ptr_LocationRange::new_default_delete_LocationRange_0_LocationRange_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_LocationRange_ptr(state, value.get()) {
            return unique_ptr_LocationRange::new(&raw mut value);
        }
        unique_ptr_LocationRange::new_default_delete_LocationRange_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_Scope {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_Scope {
        let p_1 = rt::operator_new(size_of::<Scope>()) as *mut Scope;
        Scope::ctor(p_1);
        let mut value = unique_ptr_Scope::new_default_delete_Scope_0_Scope_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_Scope_ptr(state, value.get()) {
            return unique_ptr_Scope::new(&raw mut value);
        }
        unique_ptr_Scope::new_default_delete_Scope_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_ScriptPosition {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_ScriptPosition {
        let mut value = unique_ptr_ScriptPosition::new_default_delete_ScriptPosition_0_ScriptPosition_ptr(rt::new_at(
            rt::operator_new(size_of::<ScriptPosition>()) as *mut ScriptPosition,
            ScriptPosition::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_ScriptPosition_ptr(state, value.get()) {
            return unique_ptr_ScriptPosition::new(&raw mut value);
        }
        unique_ptr_ScriptPosition::new_default_delete_ScriptPosition_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_SamplingHeapProfileNode {
        let mut value = unique_ptr_SamplingHeapProfileNode::new_00b5(rt::new_at(
            rt::operator_new(size_of::<SamplingHeapProfileNode>()) as *mut SamplingHeapProfileNode,
            SamplingHeapProfileNode::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_SamplingHeapProfileNode_ptr(state, value.get()) {
            return unique_ptr_SamplingHeapProfileNode::new(&raw mut value);
        }
        unique_ptr_SamplingHeapProfileNode::new_db1a(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_SamplingHeapProfileSample {
        let mut value = unique_ptr_SamplingHeapProfileSample::new_81c7(rt::new_at(
            rt::operator_new(size_of::<SamplingHeapProfileSample>()) as *mut SamplingHeapProfileSample,
            SamplingHeapProfileSample::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_SamplingHeapProfileSample_ptr(state, value.get()) {
            return unique_ptr_SamplingHeapProfileSample::new(&raw mut value);
        }
        unique_ptr_SamplingHeapProfileSample::new_cc34(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_CoverageRange {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_CoverageRange {
        let mut value = unique_ptr_CoverageRange::new_default_delete_CoverageRange_0_CoverageRange_ptr(rt::new_at(
            rt::operator_new(size_of::<CoverageRange>()) as *mut CoverageRange,
            CoverageRange::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CoverageRange_ptr(state, value.get()) {
            return unique_ptr_CoverageRange::new(&raw mut value);
        }
        unique_ptr_CoverageRange::new_default_delete_CoverageRange_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_FunctionCoverage {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_FunctionCoverage {
        let p_1 = rt::operator_new(size_of::<FunctionCoverage>()) as *mut FunctionCoverage;
        FunctionCoverage::ctor(p_1);
        let mut value = unique_ptr_FunctionCoverage::new_a4e5(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_FunctionCoverage_ptr(state, value.get()) {
            return unique_ptr_FunctionCoverage::new(&raw mut value);
        }
        unique_ptr_FunctionCoverage::new_9111(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_PositionTickInfo {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_PositionTickInfo {
        let mut value = unique_ptr_PositionTickInfo::new_45ed(rt::new_at(
            rt::operator_new(size_of::<PositionTickInfo>()) as *mut PositionTickInfo,
            PositionTickInfo::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_PositionTickInfo_ptr(state, value.get()) {
            return unique_ptr_PositionTickInfo::new(&raw mut value);
        }
        unique_ptr_PositionTickInfo::new_30f6(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_ProfileNode {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_ProfileNode {
        let p_1 = rt::operator_new(size_of::<ProfileNode>()) as *mut ProfileNode;
        ProfileNode::ctor(p_1);
        let mut value = unique_ptr_ProfileNode::new_default_delete_ProfileNode_0_ProfileNode_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_ProfileNode_ptr(state, value.get()) {
            return unique_ptr_ProfileNode::new(&raw mut value);
        }
        unique_ptr_ProfileNode::new_default_delete_ProfileNode_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_CallArgument {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_CallArgument {
        let mut value = unique_ptr_CallArgument::new_default_delete_CallArgument_0_CallArgument_ptr(rt::new_at(
            rt::operator_new(size_of::<CallArgument>()) as *mut CallArgument,
            CallArgument::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CallArgument_ptr(state, value.get()) {
            return unique_ptr_CallArgument::new(&raw mut value);
        }
        unique_ptr_CallArgument::new_default_delete_CallArgument_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_CallFrame {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> __Cr_unique_ptr_CallFrame_2b440 {
        let p_1 = rt::operator_new(size_of::<CallFrame>()) as *mut CallFrame;
        CallFrame::ctor(p_1);
        let mut value = __Cr_unique_ptr_CallFrame_2b440::new_default_delete_CallFrame_0_CallFrame_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CallFrame_ptr(state, value.get()) {
            return __Cr_unique_ptr_CallFrame_2b440::new(&raw mut value);
        }
        __Cr_unique_ptr_CallFrame_2b440::new_default_delete_CallFrame_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_CustomPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_CustomPreview {
        let p_1 = rt::operator_new(size_of::<CustomPreview>()) as *mut CustomPreview;
        CustomPreview::ctor(p_1);
        let mut value = unique_ptr_CustomPreview::new_default_delete_CustomPreview_0_CustomPreview_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CustomPreview_ptr(state, value.get()) {
            return unique_ptr_CustomPreview::new(&raw mut value);
        }
        unique_ptr_CustomPreview::new_default_delete_CustomPreview_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_DeepSerializedValue {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> __Cr_unique_ptr_DeepSerializedValue_2f7ec {
        let p_1 = rt::operator_new(size_of::<DeepSerializedValue>()) as *mut DeepSerializedValue;
        DeepSerializedValue::ctor(p_1);
        let mut value = __Cr_unique_ptr_DeepSerializedValue_2f7ec::new_ea08(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_DeepSerializedValue_ptr(state, value.get()) {
            return __Cr_unique_ptr_DeepSerializedValue_2f7ec::new(&raw mut value);
        }
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::new_f8f3(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_EntryPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_EntryPreview {
        let mut value = unique_ptr_EntryPreview::new_default_delete_EntryPreview_0_EntryPreview_ptr(rt::new_at(
            rt::operator_new(size_of::<EntryPreview>()) as *mut EntryPreview,
            EntryPreview::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_EntryPreview_ptr(state, value.get()) {
            return unique_ptr_EntryPreview::new(&raw mut value);
        }
        unique_ptr_EntryPreview::new_default_delete_EntryPreview_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_ObjectPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_ObjectPreview {
        let p_1 = rt::operator_new(size_of::<ObjectPreview>()) as *mut ObjectPreview;
        ObjectPreview::ctor(p_1);
        let mut value = unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0_ObjectPreview_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_ObjectPreview_ptr(state, value.get()) {
            return unique_ptr_ObjectPreview::new(&raw mut value);
        }
        unique_ptr_ObjectPreview::new_default_delete_ObjectPreview_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_PropertyPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_PropertyPreview {
        let p_1 = rt::operator_new(size_of::<PropertyPreview>()) as *mut PropertyPreview;
        PropertyPreview::ctor(p_1);
        let mut value = unique_ptr_PropertyPreview::new_default_delete_PropertyPreview_0_PropertyPreview_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_PropertyPreview_ptr(state, value.get()) {
            return unique_ptr_PropertyPreview::new(&raw mut value);
        }
        unique_ptr_PropertyPreview::new_default_delete_PropertyPreview_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_RemoteObject {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> __Cr_unique_ptr_RemoteObject_46b3c {
        let p_1 = rt::operator_new(size_of::<RemoteObject>()) as *mut RemoteObject;
        RemoteObject::ctor(p_1);
        let mut value = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0_RemoteObject_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_RemoteObject_ptr(state, value.get()) {
            return __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut value);
        }
        __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        )
    }
}

impl DeserializableProtocolObject_SerializationOptions {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> unique_ptr_SerializationOptions {
        let p_1 = rt::operator_new(size_of::<SerializationOptions>()) as *mut SerializationOptions;
        SerializationOptions::ctor(p_1);
        let mut value = unique_ptr_SerializationOptions::new_f60d(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_SerializationOptions_ptr(state, value.get()) {
            return unique_ptr_SerializationOptions::new(&raw mut value);
        }
        unique_ptr_SerializationOptions::new_0a7a(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_StackTrace {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> __Cr_unique_ptr_StackTrace_d8333 {
        let mut value = __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0_StackTrace_ptr(rt::new_at(
            rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
            StackTrace::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_StackTrace_ptr(state, value.get()) {
            return __Cr_unique_ptr_StackTrace_d8333::new(&raw mut value);
        }
        __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject_StackTraceId {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState) -> __Cr_unique_ptr_StackTraceId_8b5b0 {
        let p_1 = rt::operator_new(size_of::<StackTraceId>()) as *mut StackTraceId;
        StackTraceId::ctor(p_1);
        let mut value = __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0_StackTraceId_ptr(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_StackTraceId_ptr(state, value.get()) {
            return __Cr_unique_ptr_StackTraceId_8b5b0::new(&raw mut value);
        }
        __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ConsoleMessage_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ConsoleMessage, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ConsoleMessage),
    pub delete: unsafe fn(*mut ProtocolObject_ConsoleMessage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ConsoleMessage {
    pub base: Serializable,
}

pub static ProtocolObject_ConsoleMessage_VTABLE: rt::Const<(rt::VTable<ProtocolObject_ConsoleMessage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_ConsoleMessage_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_ConsoleMessage::dtor,
            delete: |p0| unsafe {
                ProtocolObject_ConsoleMessage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_ConsoleMessage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_BreakLocation_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_BreakLocation, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_BreakLocation),
    pub delete: unsafe fn(*mut ProtocolObject_BreakLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_BreakLocation {
    pub base: Serializable,
}

pub static ProtocolObject_BreakLocation_VTABLE: rt::Const<(rt::VTable<ProtocolObject_BreakLocation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_BreakLocation_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_BreakLocation::dtor,
            delete: |p0| unsafe {
                ProtocolObject_BreakLocation::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_BreakLocation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolObject_CallFrame_vtable_4e898 {
    pub AppendSerialized: unsafe fn(*const v8_crdtp_ProtocolObject_CallFrame_b4d00, *mut vector_u8),
    pub destroy: unsafe fn(*mut v8_crdtp_ProtocolObject_CallFrame_b4d00),
    pub delete: unsafe fn(*mut v8_crdtp_ProtocolObject_CallFrame_b4d00),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolObject_CallFrame_b4d00 {
    pub base: Serializable,
}

pub static v8_crdtp_ProtocolObject_CallFrame_VTABLE_1b2e3: rt::Const<(
    rt::VTable<v8_crdtp_ProtocolObject_CallFrame_vtable_4e898>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: v8_crdtp_ProtocolObject_CallFrame_vtable_4e898 {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: v8_crdtp_ProtocolObject_CallFrame_b4d00::dtor,
        delete: |p0| unsafe {
            v8_crdtp_ProtocolObject_CallFrame_b4d00::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl v8_crdtp_ProtocolObject_CallFrame_b4d00 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_DebugSymbols_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_DebugSymbols, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_DebugSymbols),
    pub delete: unsafe fn(*mut ProtocolObject_DebugSymbols),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_DebugSymbols {
    pub base: Serializable,
}

pub static ProtocolObject_DebugSymbols_VTABLE: rt::Const<(rt::VTable<ProtocolObject_DebugSymbols_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_DebugSymbols_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_DebugSymbols::dtor,
            delete: |p0| unsafe {
                ProtocolObject_DebugSymbols::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_DebugSymbols {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Location_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_Location, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_Location),
    pub delete: unsafe fn(*mut ProtocolObject_Location),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Location {
    pub base: Serializable,
}

pub static ProtocolObject_Location_VTABLE: rt::Const<(rt::VTable<ProtocolObject_Location_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_Location_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_Location::dtor,
            delete: |p0| unsafe {
                ProtocolObject_Location::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_Location {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_LocationRange_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_LocationRange, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_LocationRange),
    pub delete: unsafe fn(*mut ProtocolObject_LocationRange),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_LocationRange {
    pub base: Serializable,
}

pub static ProtocolObject_LocationRange_VTABLE: rt::Const<(rt::VTable<ProtocolObject_LocationRange_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_LocationRange_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_LocationRange::dtor,
            delete: |p0| unsafe {
                ProtocolObject_LocationRange::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_LocationRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ResolvedBreakpoint_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ResolvedBreakpoint, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ResolvedBreakpoint),
    pub delete: unsafe fn(*mut ProtocolObject_ResolvedBreakpoint),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ResolvedBreakpoint {
    pub base: Serializable,
}

pub static ProtocolObject_ResolvedBreakpoint_VTABLE: rt::Const<
    (rt::VTable<ProtocolObject_ResolvedBreakpoint_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_ResolvedBreakpoint_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_ResolvedBreakpoint::dtor,
        delete: |p0| unsafe {
            ProtocolObject_ResolvedBreakpoint::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Scope_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_Scope, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_Scope),
    pub delete: unsafe fn(*mut ProtocolObject_Scope),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Scope {
    pub base: Serializable,
}

pub static ProtocolObject_Scope_VTABLE: rt::Const<(rt::VTable<ProtocolObject_Scope_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_Scope_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_Scope::dtor,
            delete: |p0| unsafe {
                ProtocolObject_Scope::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ScriptPosition_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ScriptPosition, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ScriptPosition),
    pub delete: unsafe fn(*mut ProtocolObject_ScriptPosition),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ScriptPosition {
    pub base: Serializable,
}

pub static ProtocolObject_ScriptPosition_VTABLE: rt::Const<(rt::VTable<ProtocolObject_ScriptPosition_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_ScriptPosition_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_ScriptPosition::dtor,
            delete: |p0| unsafe {
                ProtocolObject_ScriptPosition::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_ScriptPosition {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SearchMatch_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_SearchMatch, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_SearchMatch),
    pub delete: unsafe fn(*mut ProtocolObject_SearchMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SearchMatch {
    pub base: Serializable,
}

pub static ProtocolObject_SearchMatch_VTABLE: rt::Const<(rt::VTable<ProtocolObject_SearchMatch_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_SearchMatch_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_SearchMatch::dtor,
            delete: |p0| unsafe {
                ProtocolObject_SearchMatch::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_SearchMatch {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_WasmDisassemblyChunk_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_WasmDisassemblyChunk, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_WasmDisassemblyChunk),
    pub delete: unsafe fn(*mut ProtocolObject_WasmDisassemblyChunk),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_WasmDisassemblyChunk {
    pub base: Serializable,
}

pub static ProtocolObject_WasmDisassemblyChunk_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_WasmDisassemblyChunk_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_WasmDisassemblyChunk_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_WasmDisassemblyChunk::dtor,
        delete: |p0| unsafe {
            ProtocolObject_WasmDisassemblyChunk::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SamplingHeapProfile_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_SamplingHeapProfile, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_SamplingHeapProfile),
    pub delete: unsafe fn(*mut ProtocolObject_SamplingHeapProfile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SamplingHeapProfile {
    pub base: Serializable,
}

pub static ProtocolObject_SamplingHeapProfile_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_SamplingHeapProfile_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_SamplingHeapProfile_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_SamplingHeapProfile::dtor,
        delete: |p0| unsafe {
            ProtocolObject_SamplingHeapProfile::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_SamplingHeapProfile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SamplingHeapProfileNode_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_SamplingHeapProfileNode, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_SamplingHeapProfileNode),
    pub delete: unsafe fn(*mut ProtocolObject_SamplingHeapProfileNode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SamplingHeapProfileNode {
    pub base: Serializable,
}

pub static ProtocolObject_SamplingHeapProfileNode_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_SamplingHeapProfileNode_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_SamplingHeapProfileNode_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_SamplingHeapProfileNode::dtor,
        delete: |p0| unsafe {
            ProtocolObject_SamplingHeapProfileNode::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SamplingHeapProfileSample_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_SamplingHeapProfileSample, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_SamplingHeapProfileSample),
    pub delete: unsafe fn(*mut ProtocolObject_SamplingHeapProfileSample),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SamplingHeapProfileSample {
    pub base: Serializable,
}

pub static ProtocolObject_SamplingHeapProfileSample_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_SamplingHeapProfileSample_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_SamplingHeapProfileSample_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_SamplingHeapProfileSample::dtor,
        delete: |p0| unsafe {
            ProtocolObject_SamplingHeapProfileSample::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_CoverageRange_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_CoverageRange, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_CoverageRange),
    pub delete: unsafe fn(*mut ProtocolObject_CoverageRange),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_CoverageRange {
    pub base: Serializable,
}

pub static ProtocolObject_CoverageRange_VTABLE: rt::Const<(rt::VTable<ProtocolObject_CoverageRange_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_CoverageRange_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_CoverageRange::dtor,
            delete: |p0| unsafe {
                ProtocolObject_CoverageRange::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_CoverageRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_FunctionCoverage_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_FunctionCoverage, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_FunctionCoverage),
    pub delete: unsafe fn(*mut ProtocolObject_FunctionCoverage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_FunctionCoverage {
    pub base: Serializable,
}

pub static ProtocolObject_FunctionCoverage_VTABLE: rt::Const<(rt::VTable<ProtocolObject_FunctionCoverage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_FunctionCoverage_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_FunctionCoverage::dtor,
            delete: |p0| unsafe {
                ProtocolObject_FunctionCoverage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_FunctionCoverage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PositionTickInfo_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_PositionTickInfo, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_PositionTickInfo),
    pub delete: unsafe fn(*mut ProtocolObject_PositionTickInfo),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PositionTickInfo {
    pub base: Serializable,
}

pub static ProtocolObject_PositionTickInfo_VTABLE: rt::Const<(rt::VTable<ProtocolObject_PositionTickInfo_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_PositionTickInfo_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_PositionTickInfo::dtor,
            delete: |p0| unsafe {
                ProtocolObject_PositionTickInfo::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_PositionTickInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Profile_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_Profile, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_Profile),
    pub delete: unsafe fn(*mut ProtocolObject_Profile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Profile {
    pub base: Serializable,
}

pub static ProtocolObject_Profile_VTABLE: rt::Const<(rt::VTable<ProtocolObject_Profile_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_Profile_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_Profile::dtor,
            delete: |p0| unsafe {
                ProtocolObject_Profile::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_Profile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ProfileNode_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ProfileNode, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ProfileNode),
    pub delete: unsafe fn(*mut ProtocolObject_ProfileNode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ProfileNode {
    pub base: Serializable,
}

pub static ProtocolObject_ProfileNode_VTABLE: rt::Const<(rt::VTable<ProtocolObject_ProfileNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_ProfileNode_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_ProfileNode::dtor,
            delete: |p0| unsafe {
                ProtocolObject_ProfileNode::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_ProfileNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ScriptCoverage_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ScriptCoverage, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ScriptCoverage),
    pub delete: unsafe fn(*mut ProtocolObject_ScriptCoverage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ScriptCoverage {
    pub base: Serializable,
}

pub static ProtocolObject_ScriptCoverage_VTABLE: rt::Const<(rt::VTable<ProtocolObject_ScriptCoverage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_ScriptCoverage_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_ScriptCoverage::dtor,
            delete: |p0| unsafe {
                ProtocolObject_ScriptCoverage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_ScriptCoverage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_CallArgument_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_CallArgument, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_CallArgument),
    pub delete: unsafe fn(*mut ProtocolObject_CallArgument),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_CallArgument {
    pub base: Serializable,
}

pub static ProtocolObject_CallArgument_VTABLE: rt::Const<(rt::VTable<ProtocolObject_CallArgument_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_CallArgument_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_CallArgument::dtor,
            delete: |p0| unsafe {
                ProtocolObject_CallArgument::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_CallArgument {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolObject_CallFrame_vtable_92492 {
    pub AppendSerialized: unsafe fn(*const v8_crdtp_ProtocolObject_CallFrame_75c0d, *mut vector_u8),
    pub destroy: unsafe fn(*mut v8_crdtp_ProtocolObject_CallFrame_75c0d),
    pub delete: unsafe fn(*mut v8_crdtp_ProtocolObject_CallFrame_75c0d),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolObject_CallFrame_75c0d {
    pub base: Serializable,
}

pub static v8_crdtp_ProtocolObject_CallFrame_VTABLE_3c9a9: rt::Const<(
    rt::VTable<v8_crdtp_ProtocolObject_CallFrame_vtable_92492>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: v8_crdtp_ProtocolObject_CallFrame_vtable_92492 {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: v8_crdtp_ProtocolObject_CallFrame_75c0d::dtor,
        delete: |p0| unsafe {
            v8_crdtp_ProtocolObject_CallFrame_75c0d::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl v8_crdtp_ProtocolObject_CallFrame_75c0d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_CustomPreview_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_CustomPreview, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_CustomPreview),
    pub delete: unsafe fn(*mut ProtocolObject_CustomPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_CustomPreview {
    pub base: Serializable,
}

pub static ProtocolObject_CustomPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_CustomPreview_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_CustomPreview_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_CustomPreview::dtor,
            delete: |p0| unsafe {
                ProtocolObject_CustomPreview::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_CustomPreview {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_DeepSerializedValue_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_DeepSerializedValue, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_DeepSerializedValue),
    pub delete: unsafe fn(*mut ProtocolObject_DeepSerializedValue),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_DeepSerializedValue {
    pub base: Serializable,
}

pub static ProtocolObject_DeepSerializedValue_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_DeepSerializedValue_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_DeepSerializedValue_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_DeepSerializedValue::dtor,
        delete: |p0| unsafe {
            ProtocolObject_DeepSerializedValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_DeepSerializedValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_EntryPreview_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_EntryPreview, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_EntryPreview),
    pub delete: unsafe fn(*mut ProtocolObject_EntryPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_EntryPreview {
    pub base: Serializable,
}

pub static ProtocolObject_EntryPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_EntryPreview_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_EntryPreview_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_EntryPreview::dtor,
            delete: |p0| unsafe {
                ProtocolObject_EntryPreview::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_EntryPreview {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ExceptionDetails_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ExceptionDetails, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ExceptionDetails),
    pub delete: unsafe fn(*mut ProtocolObject_ExceptionDetails),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ExceptionDetails {
    pub base: Serializable,
}

pub static ProtocolObject_ExceptionDetails_VTABLE: rt::Const<(rt::VTable<ProtocolObject_ExceptionDetails_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_ExceptionDetails_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_ExceptionDetails::dtor,
            delete: |p0| unsafe {
                ProtocolObject_ExceptionDetails::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_ExceptionDetails {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ExecutionContextDescription_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ExecutionContextDescription, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ExecutionContextDescription),
    pub delete: unsafe fn(*mut ProtocolObject_ExecutionContextDescription),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ExecutionContextDescription {
    pub base: Serializable,
}

pub static ProtocolObject_ExecutionContextDescription_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_ExecutionContextDescription_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_ExecutionContextDescription_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_ExecutionContextDescription::dtor,
        delete: |p0| unsafe {
            ProtocolObject_ExecutionContextDescription::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_ExecutionContextDescription {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_InternalPropertyDescriptor_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_InternalPropertyDescriptor, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_InternalPropertyDescriptor),
    pub delete: unsafe fn(*mut ProtocolObject_InternalPropertyDescriptor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_InternalPropertyDescriptor {
    pub base: Serializable,
}

pub static ProtocolObject_InternalPropertyDescriptor_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_InternalPropertyDescriptor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_InternalPropertyDescriptor_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_InternalPropertyDescriptor::dtor,
        delete: |p0| unsafe {
            ProtocolObject_InternalPropertyDescriptor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_InternalPropertyDescriptor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ObjectPreview_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_ObjectPreview, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_ObjectPreview),
    pub delete: unsafe fn(*mut ProtocolObject_ObjectPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_ObjectPreview {
    pub base: Serializable,
}

pub static ProtocolObject_ObjectPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_ObjectPreview_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_ObjectPreview_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_ObjectPreview::dtor,
            delete: |p0| unsafe {
                ProtocolObject_ObjectPreview::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_ObjectPreview {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PrivatePropertyDescriptor_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_PrivatePropertyDescriptor, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_PrivatePropertyDescriptor),
    pub delete: unsafe fn(*mut ProtocolObject_PrivatePropertyDescriptor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PrivatePropertyDescriptor {
    pub base: Serializable,
}

pub static ProtocolObject_PrivatePropertyDescriptor_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_PrivatePropertyDescriptor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_PrivatePropertyDescriptor_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_PrivatePropertyDescriptor::dtor,
        delete: |p0| unsafe {
            ProtocolObject_PrivatePropertyDescriptor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_PrivatePropertyDescriptor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PropertyDescriptor_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_PropertyDescriptor, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_PropertyDescriptor),
    pub delete: unsafe fn(*mut ProtocolObject_PropertyDescriptor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PropertyDescriptor {
    pub base: Serializable,
}

pub static ProtocolObject_PropertyDescriptor_VTABLE: rt::Const<
    (rt::VTable<ProtocolObject_PropertyDescriptor_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_PropertyDescriptor_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_PropertyDescriptor::dtor,
        delete: |p0| unsafe {
            ProtocolObject_PropertyDescriptor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_PropertyDescriptor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PropertyPreview_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_PropertyPreview, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_PropertyPreview),
    pub delete: unsafe fn(*mut ProtocolObject_PropertyPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_PropertyPreview {
    pub base: Serializable,
}

pub static ProtocolObject_PropertyPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_PropertyPreview_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_PropertyPreview_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_PropertyPreview::dtor,
            delete: |p0| unsafe {
                ProtocolObject_PropertyPreview::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_PropertyPreview {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_RemoteObject_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_RemoteObject, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_RemoteObject),
    pub delete: unsafe fn(*mut ProtocolObject_RemoteObject),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_RemoteObject {
    pub base: Serializable,
}

pub static ProtocolObject_RemoteObject_VTABLE: rt::Const<(rt::VTable<ProtocolObject_RemoteObject_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_RemoteObject_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_RemoteObject::dtor,
            delete: |p0| unsafe {
                ProtocolObject_RemoteObject::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_RemoteObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SerializationOptions_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_SerializationOptions, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_SerializationOptions),
    pub delete: unsafe fn(*mut ProtocolObject_SerializationOptions),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_SerializationOptions {
    pub base: Serializable,
}

pub static ProtocolObject_SerializationOptions_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_SerializationOptions_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_SerializationOptions_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject_SerializationOptions::dtor,
        delete: |p0| unsafe {
            ProtocolObject_SerializationOptions::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProtocolObject_SerializationOptions {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_StackTrace_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_StackTrace, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_StackTrace),
    pub delete: unsafe fn(*mut ProtocolObject_StackTrace),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_StackTrace {
    pub base: Serializable,
}

pub static ProtocolObject_StackTrace_VTABLE: rt::Const<(rt::VTable<ProtocolObject_StackTrace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_StackTrace_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_StackTrace::dtor,
            delete: |p0| unsafe {
                ProtocolObject_StackTrace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_StackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_StackTraceId_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_StackTraceId, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_StackTraceId),
    pub delete: unsafe fn(*mut ProtocolObject_StackTraceId),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_StackTraceId {
    pub base: Serializable,
}

pub static ProtocolObject_StackTraceId_VTABLE: rt::Const<(rt::VTable<ProtocolObject_StackTraceId_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_StackTraceId_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_StackTraceId::dtor,
            delete: |p0| unsafe {
                ProtocolObject_StackTraceId::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_StackTraceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Domain_vtable {
    pub AppendSerialized: unsafe fn(*const ProtocolObject_Domain, *mut vector_u8),
    pub destroy: unsafe fn(*mut ProtocolObject_Domain),
    pub delete: unsafe fn(*mut ProtocolObject_Domain),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_Domain {
    pub base: Serializable,
}

pub static ProtocolObject_Domain_VTABLE: rt::Const<(rt::VTable<ProtocolObject_Domain_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_Domain_vtable {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject_Domain::dtor,
            delete: |p0| unsafe {
                ProtocolObject_Domain::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProtocolObject_Domain {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }
}

impl ProtocolObject_Location {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Location {
        let mut serialized = vector_u8::new();
        let _serialized = rt::guard(&raw mut serialized);
        Location::AppendSerialized(this as *const Location, &raw mut serialized);
        unique_ptr_Location::new(StatusOr_unique_ptr_Location::value(
            &mut rt::scoped(DeserializableProtocolObject_Location::ReadFrom(
                &mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut serialized)).0,
            ))
            .0,
        ))
    }
}

impl ProtocolObject_PropertyPreview {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_PropertyPreview {
        let mut serialized = vector_u8::new();
        let _serialized = rt::guard(&raw mut serialized);
        PropertyPreview::AppendSerialized(this as *const PropertyPreview, &raw mut serialized);
        unique_ptr_PropertyPreview::new(StatusOr_unique_ptr_PropertyPreview::value(
            &mut rt::scoped(DeserializableProtocolObject_PropertyPreview::ReadFrom(
                &mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut serialized)).0,
            ))
            .0,
        ))
    }
}

impl ProtocolObject_ConsoleMessage {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ConsoleMessage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_BreakLocation {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_BreakLocation_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl v8_crdtp_ProtocolObject_CallFrame_b4d00 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const v8_crdtp_ProtocolObject_CallFrame_VTABLE_1b2e3.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_DebugSymbols {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_DebugSymbols_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_Location {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_Location_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_LocationRange {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_LocationRange_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ResolvedBreakpoint_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_Scope {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_Scope_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_ScriptPosition {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ScriptPosition_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_SearchMatch {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_SearchMatch_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_WasmDisassemblyChunk_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_SamplingHeapProfile {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_SamplingHeapProfile_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_SamplingHeapProfileNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_SamplingHeapProfileSample_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_CoverageRange {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_CoverageRange_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_FunctionCoverage {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_FunctionCoverage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_PositionTickInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_PositionTickInfo_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_Profile {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_Profile_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_ProfileNode {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ProfileNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_ScriptCoverage {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ScriptCoverage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_CallArgument {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_CallArgument_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl v8_crdtp_ProtocolObject_CallFrame_75c0d {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const v8_crdtp_ProtocolObject_CallFrame_VTABLE_3c9a9.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_CustomPreview {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_CustomPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_DeepSerializedValue {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_DeepSerializedValue_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_EntryPreview {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_EntryPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_ExceptionDetails {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ExceptionDetails_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_ExecutionContextDescription {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ExecutionContextDescription_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_InternalPropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_InternalPropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_ObjectPreview {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_ObjectPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_PrivatePropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_PrivatePropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_PropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_PropertyPreview {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_PropertyPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_RemoteObject {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_RemoteObject_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_SerializationOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_SerializationOptions_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_StackTrace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_StackTrace_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_StackTraceId {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_StackTraceId_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject_Domain {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const ProtocolObject_Domain_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ConsoleMessage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_BreakLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_CallFrame_deb46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_DebugSymbols {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_Location {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ResolvedBreakpoint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_Scope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ScriptPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_SearchMatch {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_WasmDisassemblyChunk {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_SamplingHeapProfile {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_SamplingHeapProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_SamplingHeapProfileSample {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_CoverageRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_FunctionCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_PositionTickInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_Profile {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ScriptCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_CallFrame_3aef7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_CustomPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_DeepSerializedValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_EntryPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ExceptionDetails {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ExecutionContextDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_InternalPropertyDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_ObjectPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_PrivatePropertyDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_PropertyDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_PropertyPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_RemoteObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_StackTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_StackTraceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_Domain {
    pub _empty: u8,
}

impl ProtocolTypeTraits_ConsoleMessage {
    #[inline]
    pub unsafe fn Serialize(value: *const ConsoleMessage, bytes: *mut vector_u8) {
        ConsoleMessage::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_BreakLocation {
    #[inline]
    pub unsafe fn Serialize(value: *const BreakLocation, bytes: *mut vector_u8) {
        BreakLocation::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_CallFrame_deb46 {
    #[inline]
    pub unsafe fn Serialize(
        value: *const crate::gen_::src::inspector::protocol::Debugger::CallFrame,
        bytes: *mut vector_u8,
    ) {
        crate::gen_::src::inspector::protocol::Debugger::CallFrame::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_DebugSymbols {
    #[inline]
    pub unsafe fn Serialize(value: *const DebugSymbols, bytes: *mut vector_u8) {
        DebugSymbols::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_Location {
    #[inline]
    pub unsafe fn Serialize(value: *const Location, bytes: *mut vector_u8) { Location::AppendSerialized(value, bytes); }
}

impl ProtocolTypeTraits_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn Serialize(value: *const ResolvedBreakpoint, bytes: *mut vector_u8) {
        ResolvedBreakpoint::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_Scope {
    #[inline]
    pub unsafe fn Serialize(value: *const Scope, bytes: *mut vector_u8) { Scope::AppendSerialized(value, bytes); }
}

impl ProtocolTypeTraits_ScriptPosition {
    #[inline]
    pub unsafe fn Serialize(value: *const ScriptPosition, bytes: *mut vector_u8) {
        ScriptPosition::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_SearchMatch {
    #[inline]
    pub unsafe fn Serialize(value: *const SearchMatch, bytes: *mut vector_u8) {
        SearchMatch::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn Serialize(value: *const WasmDisassemblyChunk, bytes: *mut vector_u8) {
        WasmDisassemblyChunk::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_SamplingHeapProfile {
    #[inline]
    pub unsafe fn Serialize(value: *const SamplingHeapProfile, bytes: *mut vector_u8) {
        SamplingHeapProfile::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn Serialize(value: *const SamplingHeapProfileNode, bytes: *mut vector_u8) {
        SamplingHeapProfileNode::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn Serialize(value: *const SamplingHeapProfileSample, bytes: *mut vector_u8) {
        SamplingHeapProfileSample::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_CoverageRange {
    #[inline]
    pub unsafe fn Serialize(value: *const CoverageRange, bytes: *mut vector_u8) {
        CoverageRange::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_FunctionCoverage {
    #[inline]
    pub unsafe fn Serialize(value: *const FunctionCoverage, bytes: *mut vector_u8) {
        FunctionCoverage::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_PositionTickInfo {
    #[inline]
    pub unsafe fn Serialize(value: *const PositionTickInfo, bytes: *mut vector_u8) {
        PositionTickInfo::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_Profile {
    #[inline]
    pub unsafe fn Serialize(value: *const Profile, bytes: *mut vector_u8) { Profile::AppendSerialized(value, bytes); }
}

impl ProtocolTypeTraits_ProfileNode {
    #[inline]
    pub unsafe fn Serialize(value: *const ProfileNode, bytes: *mut vector_u8) {
        ProfileNode::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_ScriptCoverage {
    #[inline]
    pub unsafe fn Serialize(value: *const ScriptCoverage, bytes: *mut vector_u8) {
        ScriptCoverage::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_CallFrame_3aef7 {
    #[inline]
    pub unsafe fn Serialize(value: *const CallFrame, bytes: *mut vector_u8) {
        CallFrame::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_CustomPreview {
    #[inline]
    pub unsafe fn Serialize(value: *const CustomPreview, bytes: *mut vector_u8) {
        CustomPreview::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_DeepSerializedValue {
    #[inline]
    pub unsafe fn Serialize(value: *const DeepSerializedValue, bytes: *mut vector_u8) {
        DeepSerializedValue::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_EntryPreview {
    #[inline]
    pub unsafe fn Serialize(value: *const EntryPreview, bytes: *mut vector_u8) {
        EntryPreview::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_ExceptionDetails {
    #[inline]
    pub unsafe fn Serialize(value: *const ExceptionDetails, bytes: *mut vector_u8) {
        ExceptionDetails::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_ExecutionContextDescription {
    #[inline]
    pub unsafe fn Serialize(value: *const ExecutionContextDescription, bytes: *mut vector_u8) {
        ExecutionContextDescription::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_InternalPropertyDescriptor {
    #[inline]
    pub unsafe fn Serialize(value: *const InternalPropertyDescriptor, bytes: *mut vector_u8) {
        InternalPropertyDescriptor::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_ObjectPreview {
    #[inline]
    pub unsafe fn Serialize(value: *const ObjectPreview, bytes: *mut vector_u8) {
        ObjectPreview::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_PrivatePropertyDescriptor {
    #[inline]
    pub unsafe fn Serialize(value: *const PrivatePropertyDescriptor, bytes: *mut vector_u8) {
        PrivatePropertyDescriptor::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_PropertyDescriptor {
    #[inline]
    pub unsafe fn Serialize(value: *const PropertyDescriptor, bytes: *mut vector_u8) {
        PropertyDescriptor::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_PropertyPreview {
    #[inline]
    pub unsafe fn Serialize(value: *const PropertyPreview, bytes: *mut vector_u8) {
        PropertyPreview::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_RemoteObject {
    #[inline]
    pub unsafe fn Serialize(value: *const RemoteObject, bytes: *mut vector_u8) {
        RemoteObject::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_StackTrace {
    #[inline]
    pub unsafe fn Serialize(value: *const StackTrace, bytes: *mut vector_u8) {
        StackTrace::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_StackTraceId {
    #[inline]
    pub unsafe fn Serialize(value: *const StackTraceId, bytes: *mut vector_u8) {
        StackTraceId::AppendSerialized(value, bytes);
    }
}

impl ProtocolTypeTraits_Domain {
    #[inline]
    pub unsafe fn Serialize(value: *const Domain, bytes: *mut vector_u8) { Domain::AppendSerialized(value, bytes); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_BreakLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_5fef7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_DebugSymbols {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_Location {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_LocationRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_ResolvedBreakpoint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_Scope {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_ScriptPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_SearchMatch {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_303f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_b07c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_CoverageRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_FunctionCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_PositionTickInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_ProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_ScriptCoverage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_CallArgument {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_0e5b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_CustomPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_DeepSerializedValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_EntryPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_8100 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_ObjectPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_892f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_PropertyDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_PropertyPreview {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_RemoteObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_SerializationOptions {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_StackTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_StackTraceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_Domain {
    pub _empty: u8,
}

impl ProtocolTypeTraits_unique_ptr_Location {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_Location) -> bool {
        let mut res = DeserializableProtocolObject_Location::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_Location::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_LocationRange {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_LocationRange) -> bool {
        let mut res = DeserializableProtocolObject_LocationRange::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_LocationRange::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_Scope {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_Scope) -> bool {
        let mut res = DeserializableProtocolObject_Scope::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_Scope::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_ScriptPosition {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_ScriptPosition) -> bool {
        let mut res = DeserializableProtocolObject_ScriptPosition::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_ScriptPosition::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_303f {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_SamplingHeapProfileNode) -> bool {
        let mut res = DeserializableProtocolObject_SamplingHeapProfileNode::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_SamplingHeapProfileNode::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_b07c {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_SamplingHeapProfileSample) -> bool {
        let mut res = DeserializableProtocolObject_SamplingHeapProfileSample::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_SamplingHeapProfileSample::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_CoverageRange) -> bool {
        let mut res = DeserializableProtocolObject_CoverageRange::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_CoverageRange::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_FunctionCoverage {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_FunctionCoverage) -> bool {
        let mut res = DeserializableProtocolObject_FunctionCoverage::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_FunctionCoverage::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_PositionTickInfo {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_PositionTickInfo) -> bool {
        let mut res = DeserializableProtocolObject_PositionTickInfo::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_PositionTickInfo::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_ProfileNode) -> bool {
        let mut res = DeserializableProtocolObject_ProfileNode::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_ProfileNode::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_CallArgument {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_CallArgument) -> bool {
        let mut res = DeserializableProtocolObject_CallArgument::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_CallArgument::op_assign(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_0e5b0 {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut __Cr_unique_ptr_CallFrame_2b440) -> bool {
        let mut res = DeserializableProtocolObject_CallFrame::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_CallFrame_2b440::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_CustomPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_CustomPreview) -> bool {
        let mut res = DeserializableProtocolObject_CustomPreview::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_CustomPreview::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_DeepSerializedValue {
    #[inline]
    pub unsafe fn Deserialize(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_DeepSerializedValue_2f7ec,
    ) -> bool {
        let mut res = DeserializableProtocolObject_DeepSerializedValue::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_EntryPreview) -> bool {
        let mut res = DeserializableProtocolObject_EntryPreview::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_EntryPreview::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_ObjectPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_ObjectPreview) -> bool {
        let mut res = DeserializableProtocolObject_ObjectPreview::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_ObjectPreview::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_PropertyPreview {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_PropertyPreview) -> bool {
        let mut res = DeserializableProtocolObject_PropertyPreview::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_PropertyPreview::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_RemoteObject {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut __Cr_unique_ptr_RemoteObject_46b3c) -> bool {
        let mut res = DeserializableProtocolObject_RemoteObject::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_SerializationOptions {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_SerializationOptions) -> bool {
        let mut res = DeserializableProtocolObject_SerializationOptions::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_SerializationOptions::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_StackTrace {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut __Cr_unique_ptr_StackTrace_d8333) -> bool {
        let mut res = DeserializableProtocolObject_StackTrace::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_StackTrace_d8333::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_StackTraceId {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut __Cr_unique_ptr_StackTraceId_8b5b0) -> bool {
        let mut res = DeserializableProtocolObject_StackTraceId::Deserialize(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_StackTraceId_8b5b0::op_assign(value, &raw mut res);
        true
    }
}

impl ProtocolTypeTraits_unique_ptr_BreakLocation {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_BreakLocation, bytes: *mut vector_u8) {
        ProtocolTypeTraits_BreakLocation::Serialize(value.op_deref_BreakLocation_ptr_0(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_5fef7 {
    #[inline]
    pub unsafe fn Serialize(value: __Cr_unique_ptr_CallFrame_bd9ae, bytes: *mut vector_u8) {
        v8_crdtp_ProtocolTypeTraits_CallFrame_deb46::Serialize(value.op_deref_CallFrame_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_DebugSymbols {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_DebugSymbols, bytes: *mut vector_u8) {
        ProtocolTypeTraits_DebugSymbols::Serialize(value.op_deref_DebugSymbols_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_Location {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_Location, bytes: *mut vector_u8) {
        ProtocolTypeTraits_Location::Serialize(value.op_deref_Location_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_ResolvedBreakpoint {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_ResolvedBreakpoint, bytes: *mut vector_u8) {
        ProtocolTypeTraits_ResolvedBreakpoint::Serialize(value.op_deref_ResolvedBreakpoint_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_Scope {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_Scope, bytes: *mut vector_u8) {
        ProtocolTypeTraits_Scope::Serialize(value.op_deref_Scope_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_SearchMatch {
    #[inline]
    pub unsafe fn Serialize(value: __Cr_unique_ptr_SearchMatch_f5056, bytes: *mut vector_u8) {
        ProtocolTypeTraits_SearchMatch::Serialize(value.op_deref_SearchMatch_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_303f {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_SamplingHeapProfileNode, bytes: *mut vector_u8) {
        ProtocolTypeTraits_SamplingHeapProfileNode::Serialize(value.op_deref_SamplingHeapProfileNode_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_b07c {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_SamplingHeapProfileSample, bytes: *mut vector_u8) {
        ProtocolTypeTraits_SamplingHeapProfileSample::Serialize(
            value.op_deref_SamplingHeapProfileSample_ptr_0(),
            bytes,
        );
    }
}

impl ProtocolTypeTraits_unique_ptr_CoverageRange {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_CoverageRange, bytes: *mut vector_u8) {
        ProtocolTypeTraits_CoverageRange::Serialize(value.op_deref_CoverageRange_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_FunctionCoverage {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_FunctionCoverage, bytes: *mut vector_u8) {
        ProtocolTypeTraits_FunctionCoverage::Serialize(value.op_deref_FunctionCoverage_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_PositionTickInfo {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_PositionTickInfo, bytes: *mut vector_u8) {
        ProtocolTypeTraits_PositionTickInfo::Serialize(value.op_deref_PositionTickInfo_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_ProfileNode {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_ProfileNode, bytes: *mut vector_u8) {
        ProtocolTypeTraits_ProfileNode::Serialize(value.op_deref_ProfileNode_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_ScriptCoverage {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_ScriptCoverage, bytes: *mut vector_u8) {
        ProtocolTypeTraits_ScriptCoverage::Serialize(value.op_deref_ScriptCoverage_ptr_0(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_0e5b0 {
    #[inline]
    pub unsafe fn Serialize(value: __Cr_unique_ptr_CallFrame_2b440, bytes: *mut vector_u8) {
        v8_crdtp_ProtocolTypeTraits_CallFrame_3aef7::Serialize(value.op_deref_CallFrame_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_EntryPreview {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_EntryPreview, bytes: *mut vector_u8) {
        ProtocolTypeTraits_EntryPreview::Serialize(value.op_deref_EntryPreview_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_8100 {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_InternalPropertyDescriptor, bytes: *mut vector_u8) {
        ProtocolTypeTraits_InternalPropertyDescriptor::Serialize(
            value.op_deref_InternalPropertyDescriptor_ptr_0(),
            bytes,
        );
    }
}

impl ProtocolTypeTraits_892f {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_PrivatePropertyDescriptor, bytes: *mut vector_u8) {
        ProtocolTypeTraits_PrivatePropertyDescriptor::Serialize(
            value.op_deref_PrivatePropertyDescriptor_ptr_0(),
            bytes,
        );
    }
}

impl ProtocolTypeTraits_unique_ptr_PropertyDescriptor {
    #[inline]
    pub unsafe fn Serialize(value: __Cr_unique_ptr_PropertyDescriptor_dfb65, bytes: *mut vector_u8) {
        ProtocolTypeTraits_PropertyDescriptor::Serialize(value.op_deref_PropertyDescriptor_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_PropertyPreview {
    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_PropertyPreview, bytes: *mut vector_u8) {
        ProtocolTypeTraits_PropertyPreview::Serialize(value.op_deref_PropertyPreview_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_RemoteObject {
    #[inline]
    pub unsafe fn Serialize(value: __Cr_unique_ptr_RemoteObject_46b3c, bytes: *mut vector_u8) {
        ProtocolTypeTraits_RemoteObject::Serialize(value.op_deref_RemoteObject_ptr_0(), bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_Domain {
    #[inline]
    pub unsafe fn Serialize(value: __Cr_unique_ptr_Domain_886c1, bytes: *mut vector_u8) {
        ProtocolTypeTraits_Domain::Serialize(value.op_deref_Domain_ptr_0(), bytes);
    }
}
