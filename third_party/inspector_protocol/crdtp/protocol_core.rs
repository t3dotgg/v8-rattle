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
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ProtocolTypeTraits, Value};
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
use crate::lib::__algorithm::lower_bound::lower_bound_const_Field_ptr_93c7;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_51e9_751e9, __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae,
    __Cr_unique_ptr_DeepSerializedValue_2f7ec, __Cr_unique_ptr_Domain_886c1, __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_StackTraceId_8b5b0,
    __Cr_unique_ptr_StackTrace_d8333, __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
    __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78, make_unique_T_712, unique_ptr_1129, unique_ptr_13db,
    unique_ptr_37ce, unique_ptr_4769, unique_ptr_61b4, unique_ptr_BreakLocation, unique_ptr_CallArgument,
    unique_ptr_ConsoleMessage, unique_ptr_CoverageRange, unique_ptr_CustomPreview, unique_ptr_DebugSymbols,
    unique_ptr_DeferredMessage, unique_ptr_DictionaryValue, unique_ptr_EntryPreview, unique_ptr_ExceptionDetails,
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
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_Binary_0, __optional_move_base_String16_0,
    __optional_storage_base_Binary, __optional_storage_base_String16,
};
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::lib::__vector::vector::{
    __Cr_vector_unique_ptr_CallFrame_38dbf, __Cr_vector_unique_ptr_CallFrame_bff3d,
    __Cr_vector_unique_ptr_Domain_d7375, __Cr_vector_unique_ptr_SearchMatch_c7530, vector_0004, vector_002f,
    vector_JsType, vector_String16, vector_c41a, vector_db6f, vector_i32, vector_span_const_i8,
    vector_unique_ptr_BreakLocation, vector_unique_ptr_CallArgument, vector_unique_ptr_CoverageRange,
    vector_unique_ptr_DebugSymbols, vector_unique_ptr_EntryPreview, vector_unique_ptr_FunctionCoverage,
    vector_unique_ptr_Location, vector_unique_ptr_LocationRange, vector_unique_ptr_PositionTickInfo,
    vector_unique_ptr_ProfileNode, vector_unique_ptr_PropertyDescriptor, vector_unique_ptr_PropertyPreview,
    vector_unique_ptr_RemoteObject, vector_unique_ptr_ResolvedBreakpoint, vector_unique_ptr_Scope,
    vector_unique_ptr_ScriptCoverage, vector_unique_ptr_ScriptPosition,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_1a11, make_unique_5151, make_unique_72f4};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, ProtocolTypeTraits_Binary, ProtocolTypeTraits_String16};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenizer, EncodeDouble, EncodeFalse, EncodeIndefiniteLengthArrayStart, EncodeIndefiniteLengthMapStart,
    EncodeInt32, EncodeStop, EncodeString8, EncodeTrue, EnvelopeEncoder, cbor_token_tag,
};
use crate::third_party::inspector_protocol::crdtp::serializable::{Serializable, Serializable_vtable};
use crate::third_party::inspector_protocol::crdtp::span::{SpanEquals, SpanLessThan};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, StatusOr, error};

impl DeserializerState {
    /// Creates a state from the raw bytes received from the peer.
    pub unsafe fn ctor(this: *mut Self, bytes: *mut vector_JsType) {
        (*this).storage_ = shared_ptr::<vector_JsType, *const vector_JsType>::new_vector_u8_0(rt::new_at(
            rt::operator_new(size_of::<vector_JsType>()) as *mut vector_JsType,
            vector_JsType::__Cr_new_T_8c437(bytes),
        ));
        CBORTokenizer::ctor(
            &raw mut (*this).tokenizer_,
            __Cr_span_af3c9::<u8, *const u8>::new_vector_u8_ref((*this).storage_.op_deref()),
        );
        (*this).status_ = Status::new();
        (*this).field_path_ = vector_span_const_i8::new();
    }

    /// Creates the state from the part of another message.
    pub unsafe fn ctor_shared_ptr_const_vector_u8(
        this: *mut Self,
        mut storage: shared_ptr<vector_JsType, *const vector_JsType>,
        span: __Cr_span_af3c9<u8, *const u8>,
    ) {
        let _storage = rt::guard(&raw mut storage);
        (*this).storage_ = shared_ptr::<vector_JsType, *const vector_JsType>::__Cr_new_T_9d0fb(&raw mut storage);
        CBORTokenizer::ctor(&raw mut (*this).tokenizer_, span);
        (*this).status_ = Status::new();
        (*this).field_path_ = vector_span_const_i8::new();
    }

    /// Registers |error|, unless the tokenizer's status is already an error.
    pub unsafe fn RegisterError(this: *mut Self, error: Error) {
        if CBORTokenizer::Status(&raw const (*this).tokenizer_).ok() {
            (*this).status_ = Status::new_Error(error, CBORTokenizer::Status(&raw const (*this).tokenizer_).pos);
        }
    }

    /// Registers |name| as a segment of the field path.
    pub unsafe fn RegisterFieldPath(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>) {
        vector_span_const_i8::__Cr_push_back_T_7444b(&raw mut (*this).field_path_, name);
    }

    /// Produces an error message considering |tokenizer.Status()|,
    /// status_, and field_path_.
    pub unsafe fn ErrorMessage(
        ret: *mut basic_string<i8>,
        this: *const Self,
        message_name: __Cr_span_af3c9<i8, *const i8>,
    ) {
        <basic_string<i8>>::ctor_0(ret, c"Failed to deserialize ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _msg = rt::guard(ret);
        <basic_string<i8>>::append___wrap_iter_const_i8_ptr_0(
            ret,
            message_name.begin(),
            message_name.__Cr_end_const_2c54d(),
        );
        let mut field = (vector_span_const_i8::size(&raw const (*this).field_path_) as i32).wrapping_sub(1);
        while field >= 0 {
            <basic_string<i8>>::append(ret, c".".as_ptr());
            <basic_string<i8>>::append___wrap_iter_const_i8_ptr_0(
                ret,
                (*vector_span_const_i8::op_index_const(&raw const (*this).field_path_, field as usize)).begin(),
                (*vector_span_const_i8::op_index_const(&raw const (*this).field_path_, field as usize))
                    .__Cr_end_const_2c54d(),
            );
            field = field.wrapping_sub(1);
        }
        let s = Self::status(this);
        if !s.ok() {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c" - ".as_ptr(), {
                    Status::ToASCIIString(t_2.p(), &raw const s);
                    t_2.live()
                });
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
        }
        core::mem::forget(_msg);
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
            let key =
                __Cr_span_af3c9::<i8, *const i8>::__Cr_new_T_usize_439_c8865(u_key.data() as *const i8, u_key.size());
            CBORTokenizer::Next(tokenizer);
            if !Self::DeserializeField(this, state, key, &raw mut seen_mandatory_fields, obj) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        // Only compute mandatory fields once per type.
        let mut missing_fields = seen_mandatory_fields ^ (*this).mandatory_field_mask_;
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
        name: __Cr_span_af3c9<i8, *const i8>,
        seen_mandatory_fields: *mut i32,
        obj: *mut rt::c_void,
    ) -> bool {
        // TODO(caseq): consider checking if the sought field is the one
        // after the last deserialized.
        let begin = (*this).fields_;
        let end = (*this).fields_.add((*this).field_count_);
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
        field_name: __Cr_span_af3c9<i8, *const i8>,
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

    pub unsafe fn Serialize(value: bool, bytes: *mut vector_JsType) {
        vector_JsType::__Cr_push_back_T_780bf(bytes, if value { EncodeTrue() } else { EncodeFalse() });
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

    pub unsafe fn Serialize(value: i32, bytes: *mut vector_JsType) { EncodeInt32(value, bytes); }
}

impl ContainerSerializer {
    pub unsafe fn ctor(this: *mut Self, bytes: *mut vector_JsType, tag: u8) {
        (*this).bytes_ = bytes;
        (*this).envelope_ = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut (*this).envelope_, (*this).bytes_);
        vector_JsType::__Cr_push_back_T_7444b((*this).bytes_, tag);
    }

    pub unsafe fn EncodeStop(this: *mut Self) {
        vector_JsType::__Cr_push_back_T_780bf((*this).bytes_, EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut (*this).envelope_, (*this).bytes_);
    }
}

impl ObjectSerializer {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).owned_bytes_ = vector_JsType::new();
        ContainerSerializer::ctor(
            &raw mut (*this).serializer_,
            &raw mut (*this).owned_bytes_,
            EncodeIndefiniteLengthMapStart(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) { vector_JsType::__Cr_dtor_6810b(&raw mut (*this).owned_bytes_); }

    pub unsafe fn Finish(this: *mut Self) -> unique_ptr_Serializable {
        ContainerSerializer::EncodeStop(&raw mut (*this).serializer_);
        Serializable::From(&mut rt::scoped(vector_JsType::__Cr_new_T_8c437(&raw mut (*this).owned_bytes_)).0)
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

    pub unsafe fn Serialize(value: f64, bytes: *mut vector_JsType) { EncodeDouble(value, bytes); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessage_vtable {
    pub AppendSerialized: unsafe fn(*const IncomingDeferredMessage, *mut vector_JsType),
    pub destroy: unsafe fn(*mut IncomingDeferredMessage),
    pub delete: unsafe fn(*mut IncomingDeferredMessage),
    pub MakeDeserializer: unsafe fn(*mut DeserializerState, *const IncomingDeferredMessage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessage {
    pub base: DeferredMessage,
    pub storage_: shared_ptr<vector_JsType, *const vector_JsType>,
    pub span_: __Cr_span_af3c9<u8, *const u8>,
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
        shared_ptr::<vector_JsType, *const vector_JsType>::dtor(&raw mut (*this).storage_);
        DeferredMessage::dtor(this as *mut DeferredMessage);
    }

    /// Creates the state from the part of another message.
    /// Note storage is opaque and is mostly to retain ownership.
    /// It may be null in case caller owns the memory and will dispose
    /// of the message synchronously.
    #[inline]
    pub unsafe fn new(
        mut storage: shared_ptr<vector_JsType, *const vector_JsType>,
        span: __Cr_span_af3c9<u8, *const u8>,
    ) -> Self {
        let _storage = rt::guard(&raw mut storage);
        let mut this = Self {
            base: DeferredMessage::new(),
            storage_: shared_ptr::<vector_JsType, *const vector_JsType>::__Cr_new_T_d58d3(storage),
            span_: span,
        };
        this.base.base.vptr = &raw const IncomingDeferredMessage_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn MakeDeserializer(ret: *mut DeserializerState, this: *const Self) {
        DeserializerState::ctor_shared_ptr_const_vector_u8(
            ret,
            shared_ptr::<vector_JsType, *const vector_JsType>::__Cr_new_T_d58d3((*this).storage_),
            (*this).span_,
        );
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        vector_JsType::__Cr_insert_T_T_T_542_3e311(
            out,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(out)),
            (*this).span_.begin(),
            (*this).span_.__Cr_end_const_2c54d(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutgoingDeferredMessage_vtable {
    pub AppendSerialized: unsafe fn(*const OutgoingDeferredMessage, *mut vector_JsType),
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
        unique_ptr_Serializable::__Cr_dtor_22eae(&raw mut (*this).serializable_);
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
            rt::temp!(t_1, vector_JsType);
            Serializable::Serialize(t_1.p(), (*this).serializable_.op_arrow());
            DeserializerState::ctor(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        let this_1 = (*this).serializable_.op_arrow() as *const Serializable;
        ((**(this_1 as *const *const Serializable_vtable)).AppendSerialized)(this_1, out);
    }
}

impl DeferredMessage {
    pub unsafe fn FromSerializable(mut serializeable: unique_ptr_Serializable) -> unique_ptr_DeferredMessage {
        let _serializeable = rt::guard(&raw mut serializeable);
        unique_ptr_DeferredMessage::__Cr_new_T_192_5224d::<OutgoingDeferredMessage>(
            &mut rt::scoped(make_unique_1a11(&raw mut serializeable)).0,
        )
    }

    pub unsafe fn FromSpan(mut bytes: __Cr_span_af3c9<u8, *const u8>) -> unique_ptr_DeferredMessage {
        unique_ptr_DeferredMessage::__Cr_new_T_192_5224d::<IncomingDeferredMessage>(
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
        let mut t_3 = CBORTokenizer::GetEnvelope(DeserializerState::tokenizer(state));
        unique_ptr_DeferredMessage::op_assign_7e1b(value, &mut rt::scoped(make_unique_72f4(*p_1, &raw mut t_3)).0);
        true
    }
}

impl ProtocolTypeTraits_DeferredMessage {
    pub unsafe fn Serialize(value: *const DeferredMessage, bytes: *mut vector_JsType) {
        ((**(value as *const *const Serializable_vtable)).AppendSerialized)(value as *const Serializable, bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerState {
    pub storage_: shared_ptr<vector_JsType, *const vector_JsType>,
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
        vector_span_const_i8::__Cr_dtor_6810b(&raw mut (*this).field_path_);
        CBORTokenizer::dtor(&raw mut (*this).tokenizer_);
        shared_ptr::<vector_JsType, *const vector_JsType>::dtor(&raw mut (*this).storage_);
    }

    #[inline]
    pub unsafe fn storage(this: *const Self) -> *const shared_ptr<vector_JsType, *const vector_JsType> {
        &raw const (*this).storage_
    }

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
    pub bytes_: *mut vector_JsType,
    pub envelope_: EnvelopeEncoder,
}

impl ContainerSerializer {
    #[inline]
    pub unsafe fn AddField_bool(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: *const bool) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        ProtocolTypeTraits_bool::Serialize(*value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_f64(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: *const f64) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        ProtocolTypeTraits_f64::Serialize(*value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_i32(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: *const i32) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        ProtocolTypeTraits_i32::Serialize(*value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_i32(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_i32,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_i32>::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_BreakLocation(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_BreakLocation,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_BreakLocation>::Serialize_vector_unique_ptr_BreakLocation_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_362f1(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_vector_unique_ptr_CallFrame_38dbf,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<__Cr_vector_unique_ptr_CallFrame_38dbf>::v8_crdtp_Serialize_vector_unique_ptr_CallFrame_ref_vector_u8_ptr_d4a0e(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_DebugSymbols(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_DebugSymbols,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_DebugSymbols>::Serialize_vector_unique_ptr_DebugSymbols_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Location(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_Location,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_Location>::Serialize_vector_unique_ptr_Location_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_f508(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_ResolvedBreakpoint,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_ResolvedBreakpoint>::Serialize_vector_unique_ptr_ResolvedBreakpoint_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Scope(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_Scope,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_Scope>::Serialize_vector_unique_ptr_Scope_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_SearchMatch(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_vector_unique_ptr_SearchMatch_c7530,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<__Cr_vector_unique_ptr_SearchMatch_c7530>::Serialize_vector_unique_ptr_SearchMatch_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_f0c2(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_002f,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_002f>::Serialize_vector_002f_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_606a(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_c41a,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_c41a>::Serialize_vector_c41a_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_CoverageRange(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_CoverageRange,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_CoverageRange>::Serialize_vector_unique_ptr_CoverageRange_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_fc8f(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_FunctionCoverage,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_FunctionCoverage>::Serialize_vector_unique_ptr_FunctionCoverage_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_e400(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_PositionTickInfo,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_PositionTickInfo>::Serialize_vector_unique_ptr_PositionTickInfo_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ProfileNode(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_ProfileNode,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_ProfileNode>::Serialize_vector_unique_ptr_ProfileNode_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ScriptCoverage(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_ScriptCoverage,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_ScriptCoverage>::Serialize_vector_unique_ptr_ScriptCoverage_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_30e06(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_vector_unique_ptr_CallFrame_bff3d,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<__Cr_vector_unique_ptr_CallFrame_bff3d>::v8_crdtp_Serialize_vector_unique_ptr_CallFrame_ref_vector_u8_ptr_145b2(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_EntryPreview(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_EntryPreview,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_EntryPreview>::Serialize_vector_unique_ptr_EntryPreview_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_4d15(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_db6f,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_db6f>::Serialize_vector_db6f_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_7a60(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_0004,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_0004>::Serialize_vector_0004_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_dc6f(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_PropertyDescriptor,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_PropertyDescriptor>::Serialize_vector_unique_ptr_PropertyDescriptor_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_83c4(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_PropertyPreview,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_PropertyPreview>::Serialize_vector_unique_ptr_PropertyPreview_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_RemoteObject(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_unique_ptr_RemoteObject,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_RemoteObject>::Serialize_vector_unique_ptr_RemoteObject_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Domain(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_vector_unique_ptr_Domain_d7375,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<__Cr_vector_unique_ptr_Domain_d7375>::Serialize_vector_unique_ptr_Domain_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_vector_String16(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const vector_String16,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_cf943::<vector_String16>::Serialize_vector_String16_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_String16(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const String16,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        ProtocolTypeTraits_String16::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_Binary(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: *const Binary) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        ProtocolTypeTraits_Binary::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ConsoleMessage(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const ConsoleMessage,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<ConsoleMessage>::Serialize_ConsoleMessage_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_Location(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const Location,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<Location>::Serialize_Location_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ScriptPosition(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const ScriptPosition,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<ScriptPosition>::Serialize_ScriptPosition_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_WasmDisassemblyChunk(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const WasmDisassemblyChunk,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<WasmDisassemblyChunk>::Serialize_WasmDisassemblyChunk_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_DictionaryValue(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const DictionaryValue,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        ProtocolTypeTraits::<DictionaryValue>::Serialize(value as *const Value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfile(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const SamplingHeapProfile,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<SamplingHeapProfile>::Serialize_SamplingHeapProfile_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfileNode(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const SamplingHeapProfileNode,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<SamplingHeapProfileNode>::Serialize_SamplingHeapProfileNode_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_Profile(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: *const Profile) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<Profile>::Serialize_Profile_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_CallFrame(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const CallFrame,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<CallFrame>::v8_crdtp_Serialize_CallFrame_ref_vector_u8_ptr_5eb88(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_CustomPreview(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const CustomPreview,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<CustomPreview>::Serialize_CustomPreview_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_DeepSerializedValue(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const DeepSerializedValue,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<DeepSerializedValue>::Serialize_DeepSerializedValue_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_ExceptionDetails(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const ExceptionDetails,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<ExceptionDetails>::Serialize_ExceptionDetails_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_ExecutionContextDescription(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const ExecutionContextDescription,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<ExecutionContextDescription>::Serialize_ExecutionContextDescription_ref(
            value,
            (*this).bytes_,
        );
    }

    #[inline]
    pub unsafe fn AddField_ObjectPreview(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const ObjectPreview,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<ObjectPreview>::Serialize_ObjectPreview_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_RemoteObject(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const RemoteObject,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<RemoteObject>::Serialize_RemoteObject_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_StackTrace(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const StackTrace,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<StackTrace>::Serialize_StackTrace_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_StackTraceId(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const StackTraceId,
    ) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        v8_crdtp_ProtocolTypeTraits_d1e59::<StackTraceId>::Serialize_StackTraceId_ref(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_Value(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: *const Value) {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                field_name.data() as *const u8,
                field_name.size(),
            ),
            (*this).bytes_,
        );
        ProtocolTypeTraits::<Value>::Serialize(value, (*this).bytes_);
    }

    #[inline]
    pub unsafe fn AddField_bool_optional_bool_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_optional_15d95<bool>,
    ) {
        if !(*value).base.base.base.base.base.__Cr_has_value_const_bef97() {
            return;
        }
        Self::AddField_bool(this, field_name, __Cr_optional_15d95::<bool>::__Cr_value_const_f94f7(value));
    }

    #[inline]
    pub unsafe fn AddField_i32_optional_i32_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_optional_15d95<i32>,
    ) {
        if !(*value).base.base.base.base.base.__Cr_has_value_const_bef97() {
            return;
        }
        Self::AddField_i32(this, field_name, __Cr_optional_15d95::<i32>::__Cr_value_const_f94f7(value));
    }

    #[inline]
    pub unsafe fn AddField_String16_optional_String16_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    ) {
        if !__optional_storage_base_String16::__Cr_has_value_const_c7ad7(&raw const (*value).base.base.base.base.base) {
            return;
        }
        Self::AddField_String16(
            this,
            field_name,
            __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_value_const_0d669(value),
        );
    }

    #[inline]
    pub unsafe fn AddField_Binary_optional_Binary_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: *const __Cr_optional_695cf<Binary, __optional_move_base_Binary_0>,
    ) {
        if !__optional_storage_base_Binary::__Cr_has_value_const_c7ad7(&raw const (*value).base.base.base.base.base) {
            return;
        }
        Self::AddField_Binary(
            this,
            field_name,
            __Cr_optional_695cf::<Binary, __optional_move_base_Binary_0>::__Cr_value_const_0d669(value),
        );
    }

    #[inline]
    pub unsafe fn AddField_vector_i32_unique_ptr_vector_i32_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_i32,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_i32(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_BreakLocation_unique_ptr_vector_unique_ptr_BreakLocation_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_BreakLocation,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_BreakLocation(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_unique_ptr_vector_unique_ptr_Call_7c5d7(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_362f1(
            this,
            field_name,
            value.op_deref(),
        );
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_DebugSymbols_unique_ptr_vector_unique_ptr_DebugSymbols_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_DebugSymbols,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_DebugSymbols(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Location_unique_ptr_vector_unique_ptr_Location_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_Location,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_Location(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_c52b(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_4769) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_f508(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Scope_unique_ptr_vector_unique_ptr_Scope_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_Scope,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_Scope(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_SearchMatch_unique_ptr_vector_unique_ptr_SearchMatch_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_SearchMatch,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_SearchMatch(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_644b(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_13db) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_f0c2(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_5022(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_c51f) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_606a(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_CoverageRange_unique_ptr_vector_unique_ptr_CoverageRange_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_CoverageRange,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_CoverageRange(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_7608(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_d8fe) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_fc8f(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_7202(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_61b4) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_e400(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ProfileNode_unique_ptr_vector_unique_ptr_ProfileNode_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_ProfileNode,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_ProfileNode(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_ScriptCoverage_unique_ptr_vector_unique_ptr_ScriptCoverage_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_ScriptCoverage,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_ScriptCoverage(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_unique_ptr_vector_unique_ptr_Call_29f0d(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_vector_unique_ptr_CallFrame_ref_7_30e06(
            this,
            field_name,
            value.op_deref(),
        );
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_EntryPreview_unique_ptr_vector_unique_ptr_EntryPreview_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_EntryPreview,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_EntryPreview(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_a7cd(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_f3a3) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_4d15(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_3fc1(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_51e9_751e9,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_7a60(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_44ca(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_37ce) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_dc6f(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_7562(this: *mut Self, field_name: __Cr_span_af3c9<i8, *const i8>, value: unique_ptr_1129) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_83c4(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_RemoteObject_unique_ptr_vector_unique_ptr_RemoteObject_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_RemoteObject,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_RemoteObject(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_unique_ptr_Domain_unique_ptr_vector_unique_ptr_Domain_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_unique_ptr_Domain,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_unique_ptr_Domain(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_vector_String16_unique_ptr_vector_String16_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_vector_String16,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_vector_String16(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_ConsoleMessage_unique_ptr_ConsoleMessage_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_ConsoleMessage,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ConsoleMessage(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_Location_unique_ptr_Location_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_Location,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_Location(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_ScriptPosition_unique_ptr_ScriptPosition_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_ScriptPosition,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ScriptPosition(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_WasmDisassemblyChunk_unique_ptr_WasmDisassemblyChunk_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_WasmDisassemblyChunk,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_WasmDisassemblyChunk(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_DictionaryValue_unique_ptr_DictionaryValue_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_DictionaryValue,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_DictionaryValue(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfile_unique_ptr_SamplingHeapProfile_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_SamplingHeapProfile,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_SamplingHeapProfile(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_SamplingHeapProfileNode_unique_ptr_SamplingHeapProfileNode_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_SamplingHeapProfileNode,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_SamplingHeapProfileNode(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_Profile_unique_ptr_Profile_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_Profile,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_Profile(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_CallFrame_unique_ptr_CallFrame_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_CallFrame_2b440,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_CallFrame(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_CustomPreview_unique_ptr_CustomPreview_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_CustomPreview,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_CustomPreview(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_DeepSerializedValue_unique_ptr_DeepSerializedValue_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_DeepSerializedValue_2f7ec,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_DeepSerializedValue(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_ExceptionDetails_unique_ptr_ExceptionDetails_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_ExceptionDetails,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ExceptionDetails(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_ExecutionContextDescription_unique_ptr_ExecutionContextDescription_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_ExecutionContextDescription,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ExecutionContextDescription(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_ObjectPreview_unique_ptr_ObjectPreview_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_ObjectPreview,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_ObjectPreview(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_RemoteObject_unique_ptr_RemoteObject_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_RemoteObject(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_StackTrace_unique_ptr_StackTrace_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_StackTrace_d8333,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_StackTrace(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_StackTraceId_unique_ptr_StackTraceId_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: __Cr_unique_ptr_StackTraceId_8b5b0,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_StackTraceId(this, field_name, value.op_deref());
    }

    #[inline]
    pub unsafe fn AddField_Value_unique_ptr_Value_ref(
        this: *mut Self,
        field_name: __Cr_span_af3c9<i8, *const i8>,
        value: unique_ptr_Value,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::AddField_Value(this, field_name, value.op_deref());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSerializer {
    pub owned_bytes_: vector_JsType,
    pub serializer_: ContainerSerializer,
}

impl rt::Destroy for ObjectSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectSerializer) { ObjectSerializer::dtor(this) }
}

impl ObjectSerializer {
    #[inline]
    pub unsafe fn AddField_f64(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>, field: *const f64) {
        ContainerSerializer::AddField_f64(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_i32(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>, field: *const i32) {
        ContainerSerializer::AddField_i32(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_bool(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: *const __Cr_optional_15d95<bool>,
    ) {
        ContainerSerializer::AddField_bool_optional_bool_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_i32(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: *const __Cr_optional_15d95<i32>,
    ) {
        ContainerSerializer::AddField_i32_optional_i32_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_String16(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: *const __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    ) {
        ContainerSerializer::AddField_String16_optional_String16_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_optional_Binary(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: *const __Cr_optional_695cf<Binary, __optional_move_base_Binary_0>,
    ) {
        ContainerSerializer::AddField_Binary_optional_Binary_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_vector_i32(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_vector_i32,
    ) {
        ContainerSerializer::AddField_vector_i32_unique_ptr_vector_i32_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_86eb(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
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
        name: __Cr_span_af3c9<i8, *const i8>,
        field: __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
    ) {
        ContainerSerializer::v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_unique_ptr_vector_unique_ptr_Call_7c5d7(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_2fa0(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_vector_unique_ptr_DebugSymbols,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_DebugSymbols_unique_ptr_vector_unique_ptr_DebugSymbols_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_3bb4(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_vector_unique_ptr_Location,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_Location_unique_ptr_vector_unique_ptr_Location_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_54c4(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>, field: unique_ptr_4769) {
        ContainerSerializer::AddField_c52b(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_817e(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_vector_unique_ptr_SearchMatch,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_SearchMatch_unique_ptr_vector_unique_ptr_SearchMatch_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_a764(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_vector_unique_ptr_ScriptCoverage,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_ScriptCoverage_unique_ptr_vector_unique_ptr_ScriptCoverage_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_62e8(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>, field: unique_ptr_f3a3) {
        ContainerSerializer::AddField_a7cd(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_3391(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: __Cr_unique_ptr_51e9_751e9,
    ) {
        ContainerSerializer::AddField_3fc1(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_7a6f(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>, field: unique_ptr_37ce) {
        ContainerSerializer::AddField_44ca(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_ec65(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_vector_unique_ptr_RemoteObject,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_RemoteObject_unique_ptr_vector_unique_ptr_RemoteObject_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_2776(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_vector_unique_ptr_Domain,
    ) {
        ContainerSerializer::AddField_vector_unique_ptr_Domain_unique_ptr_vector_unique_ptr_Domain_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_vector_String16(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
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
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_ConsoleMessage,
    ) {
        ContainerSerializer::AddField_ConsoleMessage_unique_ptr_ConsoleMessage_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_Location(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_Location,
    ) {
        ContainerSerializer::AddField_Location_unique_ptr_Location_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_WasmDisassemblyChunk(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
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
        name: __Cr_span_af3c9<i8, *const i8>,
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
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_SamplingHeapProfile,
    ) {
        ContainerSerializer::AddField_SamplingHeapProfile_unique_ptr_SamplingHeapProfile_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_Profile(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_Profile,
    ) {
        ContainerSerializer::AddField_Profile_unique_ptr_Profile_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_ExceptionDetails(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_ExceptionDetails,
    ) {
        ContainerSerializer::AddField_ExceptionDetails_unique_ptr_ExceptionDetails_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_8d47(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: unique_ptr_ExecutionContextDescription,
    ) {
        ContainerSerializer::AddField_ExecutionContextDescription_unique_ptr_ExecutionContextDescription_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_RemoteObject(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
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
        name: __Cr_span_af3c9<i8, *const i8>,
        field: __Cr_unique_ptr_StackTrace_d8333,
    ) {
        ContainerSerializer::AddField_StackTrace_unique_ptr_StackTrace_ref(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_unique_ptr_StackTraceId(
        this: *mut Self,
        name: __Cr_span_af3c9<i8, *const i8>,
        field: __Cr_unique_ptr_StackTraceId_8b5b0,
    ) {
        ContainerSerializer::AddField_StackTraceId_unique_ptr_StackTraceId_ref(
            &raw mut (*this).serializer_,
            name,
            field,
        );
    }

    #[inline]
    pub unsafe fn AddField_String16(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>, field: *const String16) {
        ContainerSerializer::AddField_String16(&raw mut (*this).serializer_, name, field);
    }

    #[inline]
    pub unsafe fn AddField_Binary(this: *mut Self, name: __Cr_span_af3c9<i8, *const i8>, field: *const Binary) {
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
    pub name: __Cr_span_af3c9<i8, *const i8>,
    pub is_optional: bool,
    pub deserializer: Option<unsafe fn(*mut DeserializerState, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_cf943<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_i32> {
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
            vector_i32::__Cr_emplace_back_1091_b65bd(value);
            if !ProtocolTypeTraits_i32::Deserialize(state, vector_i32::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize(value: *const vector_i32, bytes: *mut vector_JsType) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_i32::begin_const(value).__i_, vector_i32::end_const(value).__i_) {
            ProtocolTypeTraits_i32::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_LocationRange> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_LocationRange_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_LocationRange,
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
            vector_unique_ptr_LocationRange::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_LocationRange>::Deserialize_unique_ptr_LocationRange_ptr(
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

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_Scope> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_Scope_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_Scope,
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
            vector_unique_ptr_Scope::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_Scope>::Deserialize(
                state,
                vector_unique_ptr_Scope::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_Scope_ref(
        value: *const vector_unique_ptr_Scope,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in
            rt::each(vector_unique_ptr_Scope::begin_const(value).__i_, vector_unique_ptr_Scope::end_const(value).__i_)
        {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_Scope>::Serialize(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_ScriptPosition> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_ScriptPosition_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_ScriptPosition,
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
            vector_unique_ptr_ScriptPosition::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ScriptPosition>::Deserialize_unique_ptr_ScriptPosition_ptr(state, vector_unique_ptr_ScriptPosition::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_002f> {
    #[inline]
    pub unsafe fn Deserialize_vector_002f_ptr(state: *mut DeserializerState, value: *mut vector_002f) -> bool {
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
            vector_002f::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_SamplingHeapProfileNode>::Deserialize_unique_ptr_SamplingHeapProfileNode_ptr(state, vector_002f::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_002f_ref(value: *const vector_002f, bytes: *mut vector_JsType) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_002f::begin_const(value).__i_, vector_002f::end_const(value).__i_) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_SamplingHeapProfileNode>::Serialize_unique_ptr_SamplingHeapProfileNode_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_c41a> {
    #[inline]
    pub unsafe fn Deserialize_vector_c41a_ptr(state: *mut DeserializerState, value: *mut vector_c41a) -> bool {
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
            vector_c41a::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_SamplingHeapProfileSample>::Deserialize_unique_ptr_SamplingHeapProfileSample_ptr(state, vector_c41a::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_c41a_ref(value: *const vector_c41a, bytes: *mut vector_JsType) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_c41a::begin_const(value).__i_, vector_c41a::end_const(value).__i_) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_SamplingHeapProfileSample>::Serialize_unique_ptr_SamplingHeapProfileSample_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_CoverageRange> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_CoverageRange_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_CoverageRange,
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
            vector_unique_ptr_CoverageRange::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_CoverageRange>::Deserialize_unique_ptr_CoverageRange_ptr(
                state,
                vector_unique_ptr_CoverageRange::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_CoverageRange_ref(
        value: *const vector_unique_ptr_CoverageRange,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_CoverageRange::begin_const(value).__i_,
            vector_unique_ptr_CoverageRange::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_CoverageRange>::Serialize_unique_ptr_CoverageRange_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_FunctionCoverage> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_FunctionCoverage_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_FunctionCoverage,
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
            vector_unique_ptr_FunctionCoverage::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_FunctionCoverage>::Deserialize_unique_ptr_FunctionCoverage_ptr(state, vector_unique_ptr_FunctionCoverage::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_FunctionCoverage_ref(
        value: *const vector_unique_ptr_FunctionCoverage,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_FunctionCoverage::begin_const(value).__i_,
            vector_unique_ptr_FunctionCoverage::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_FunctionCoverage>::Serialize_unique_ptr_FunctionCoverage_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_PositionTickInfo> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_PositionTickInfo_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_PositionTickInfo,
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
            vector_unique_ptr_PositionTickInfo::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_PositionTickInfo>::Deserialize_unique_ptr_PositionTickInfo_ptr(state, vector_unique_ptr_PositionTickInfo::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_PositionTickInfo_ref(
        value: *const vector_unique_ptr_PositionTickInfo,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_PositionTickInfo::begin_const(value).__i_,
            vector_unique_ptr_PositionTickInfo::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_PositionTickInfo>::Serialize_unique_ptr_PositionTickInfo_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_ProfileNode> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_ProfileNode_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_ProfileNode,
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
            vector_unique_ptr_ProfileNode::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ProfileNode>::Deserialize_unique_ptr_ProfileNode_ptr(
                state,
                vector_unique_ptr_ProfileNode::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_ProfileNode_ref(
        value: *const vector_unique_ptr_ProfileNode,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_ProfileNode::begin_const(value).__i_,
            vector_unique_ptr_ProfileNode::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ProfileNode>::Serialize_unique_ptr_ProfileNode_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_CallArgument> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_CallArgument_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_CallArgument,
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
            vector_unique_ptr_CallArgument::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_CallArgument>::Deserialize_unique_ptr_CallArgument_ptr(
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

impl v8_crdtp_ProtocolTypeTraits_cf943<__Cr_vector_unique_ptr_CallFrame_bff3d> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_CallFrame_ptr(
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
            __Cr_vector_unique_ptr_CallFrame_bff3d::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_CallFrame_2b440>::Deserialize_unique_ptr_CallFrame_ptr(state, __Cr_vector_unique_ptr_CallFrame_bff3d::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn v8_crdtp_Serialize_vector_unique_ptr_CallFrame_ref_vector_u8_ptr_145b2(
        value: *const __Cr_vector_unique_ptr_CallFrame_bff3d,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_CallFrame_bff3d::begin_const(value).__i_,
            __Cr_vector_unique_ptr_CallFrame_bff3d::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_CallFrame_2b440>::v8_crdtp_Serialize_unique_ptr_CallFrame_ref_vector_u8_ptr_f7592(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_EntryPreview> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_EntryPreview_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_EntryPreview,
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
            vector_unique_ptr_EntryPreview::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_EntryPreview>::Deserialize_unique_ptr_EntryPreview_ptr(
                state,
                vector_unique_ptr_EntryPreview::back(value),
            ) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_EntryPreview_ref(
        value: *const vector_unique_ptr_EntryPreview,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_EntryPreview::begin_const(value).__i_,
            vector_unique_ptr_EntryPreview::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_EntryPreview>::Serialize_unique_ptr_EntryPreview_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_PropertyPreview> {
    #[inline]
    pub unsafe fn Deserialize_vector_unique_ptr_PropertyPreview_ptr(
        state: *mut DeserializerState,
        value: *mut vector_unique_ptr_PropertyPreview,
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
            vector_unique_ptr_PropertyPreview::__Cr_emplace_back_1091_3f12b(value);
            if !v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_PropertyPreview>::Deserialize_unique_ptr_PropertyPreview_ptr(state, vector_unique_ptr_PropertyPreview::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_PropertyPreview_ref(
        value: *const vector_unique_ptr_PropertyPreview,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_PropertyPreview::begin_const(value).__i_,
            vector_unique_ptr_PropertyPreview::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_PropertyPreview>::Serialize_unique_ptr_PropertyPreview_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_String16> {
    #[inline]
    pub unsafe fn Deserialize_vector_String16_ptr(state: *mut DeserializerState, value: *mut vector_String16) -> bool {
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
            vector_String16::__Cr_emplace_back_1091_b2484(value);
            if !ProtocolTypeTraits_String16::Deserialize(state, vector_String16::back(value)) {
                return false;
            }
            CBORTokenizer::Next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn Serialize_vector_String16_ref(value: *const vector_String16, bytes: *mut vector_JsType) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_String16::begin_const(value).__i_, vector_String16::end_const(value).__i_) {
            ProtocolTypeTraits_String16::Serialize(item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_BreakLocation> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_BreakLocation_ref(
        value: *const vector_unique_ptr_BreakLocation,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_BreakLocation::begin_const(value).__i_,
            vector_unique_ptr_BreakLocation::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_BreakLocation>::Serialize_unique_ptr_BreakLocation_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<__Cr_vector_unique_ptr_CallFrame_38dbf> {
    #[inline]
    pub unsafe fn v8_crdtp_Serialize_vector_unique_ptr_CallFrame_ref_vector_u8_ptr_d4a0e(
        value: *const __Cr_vector_unique_ptr_CallFrame_38dbf,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_CallFrame_38dbf::begin_const(value).__i_,
            __Cr_vector_unique_ptr_CallFrame_38dbf::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_CallFrame_bd9ae>::v8_crdtp_Serialize_unique_ptr_CallFrame_ref_vector_u8_ptr_b101d(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_DebugSymbols> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_DebugSymbols_ref(
        value: *const vector_unique_ptr_DebugSymbols,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_DebugSymbols::begin_const(value).__i_,
            vector_unique_ptr_DebugSymbols::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_DebugSymbols>::Serialize_unique_ptr_DebugSymbols_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_Location> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_Location_ref(
        value: *const vector_unique_ptr_Location,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_Location::begin_const(value).__i_,
            vector_unique_ptr_Location::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_Location>::Serialize_unique_ptr_Location_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_ResolvedBreakpoint_ref(
        value: *const vector_unique_ptr_ResolvedBreakpoint,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_ResolvedBreakpoint::begin_const(value).__i_,
            vector_unique_ptr_ResolvedBreakpoint::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ResolvedBreakpoint>::Serialize_unique_ptr_ResolvedBreakpoint_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<__Cr_vector_unique_ptr_SearchMatch_c7530> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_SearchMatch_ref(
        value: *const __Cr_vector_unique_ptr_SearchMatch_c7530,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_SearchMatch_c7530::begin_const(value).__i_,
            __Cr_vector_unique_ptr_SearchMatch_c7530::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_SearchMatch_f5056>::Serialize_unique_ptr_SearchMatch_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_ScriptCoverage> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_ScriptCoverage_ref(
        value: *const vector_unique_ptr_ScriptCoverage,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_ScriptCoverage::begin_const(value).__i_,
            vector_unique_ptr_ScriptCoverage::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ScriptCoverage>::Serialize_unique_ptr_ScriptCoverage_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_db6f> {
    #[inline]
    pub unsafe fn Serialize_vector_db6f_ref(value: *const vector_db6f, bytes: *mut vector_JsType) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_db6f::begin_const(value).__i_, vector_db6f::end_const(value).__i_) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_InternalPropertyDescriptor>::Serialize_unique_ptr_InternalPropertyDescriptor_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_0004> {
    #[inline]
    pub unsafe fn Serialize_vector_0004_ref(value: *const vector_0004, bytes: *mut vector_JsType) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(vector_0004::begin_const(value).__i_, vector_0004::end_const(value).__i_) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_PrivatePropertyDescriptor>::Serialize_unique_ptr_PrivatePropertyDescriptor_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_PropertyDescriptor> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_PropertyDescriptor_ref(
        value: *const vector_unique_ptr_PropertyDescriptor,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_PropertyDescriptor::begin_const(value).__i_,
            vector_unique_ptr_PropertyDescriptor::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_PropertyDescriptor_dfb65>::Serialize_unique_ptr_PropertyDescriptor_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<vector_unique_ptr_RemoteObject> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_RemoteObject_ref(
        value: *const vector_unique_ptr_RemoteObject,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            vector_unique_ptr_RemoteObject::begin_const(value).__i_,
            vector_unique_ptr_RemoteObject::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Serialize_unique_ptr_RemoteObject_ref(*item, bytes);
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

impl v8_crdtp_ProtocolTypeTraits_cf943<__Cr_vector_unique_ptr_Domain_d7375> {
    #[inline]
    pub unsafe fn Serialize_vector_unique_ptr_Domain_ref(
        value: *const __Cr_vector_unique_ptr_Domain_d7375,
        bytes: *mut vector_JsType,
    ) {
        rt::local!(container_serializer, ContainerSerializer);
        ContainerSerializer::ctor(container_serializer, bytes, EncodeIndefiniteLengthArrayStart());
        for item in rt::each(
            __Cr_vector_unique_ptr_Domain_d7375::begin_const(value).__i_,
            __Cr_vector_unique_ptr_Domain_d7375::end_const(value).__i_,
        ) {
            v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_Domain_886c1>::Serialize_unique_ptr_Domain_ref(
                *item, bytes,
            );
        }
        ContainerSerializer::EncodeStop(container_serializer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_f0d27<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_i32> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_i32_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_i32,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_i32>(vector_i32::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_i32>::Deserialize(state, res.get()) {
            return false;
        }
        unique_ptr_vector_i32::op_assign_unique_ptr_vector_i32_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_unique_ptr_LocationRange> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_LocationRange_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_LocationRange,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_LocationRange>(vector_unique_ptr_LocationRange::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_LocationRange>::Deserialize_vector_unique_ptr_LocationRange_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_LocationRange::op_assign_unique_ptr_vector_unique_ptr_LocationRange_ref(
            value,
            &raw mut res,
        );
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_unique_ptr_Scope> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_Scope_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_Scope,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_Scope>(vector_unique_ptr_Scope::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_Scope>::Deserialize_vector_unique_ptr_Scope_ptr(
            state,
            res.get(),
        ) {
            return false;
        }
        unique_ptr_vector_unique_ptr_Scope::op_assign_unique_ptr_vector_unique_ptr_Scope_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_unique_ptr_ScriptPosition> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_ScriptPosition_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_ScriptPosition,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_ScriptPosition>(vector_unique_ptr_ScriptPosition::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_ScriptPosition>::Deserialize_vector_unique_ptr_ScriptPosition_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_ScriptPosition::op_assign_unique_ptr_vector_unique_ptr_ScriptPosition_ref(
            value,
            &raw mut res,
        );
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_13db> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_13db_ptr(state: *mut DeserializerState, value: *mut unique_ptr_13db) -> bool {
        let mut res = make_unique_T_712::<vector_002f>(vector_002f::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_002f>::Deserialize_vector_002f_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_13db::op_assign_unique_ptr_13db_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_c51f> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_c51f_ptr(state: *mut DeserializerState, value: *mut unique_ptr_c51f) -> bool {
        let mut res = make_unique_T_712::<vector_c41a>(vector_c41a::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_c41a>::Deserialize_vector_c41a_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_c51f::op_assign_unique_ptr_c51f_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_unique_ptr_CoverageRange> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_CoverageRange_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_CoverageRange,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_CoverageRange>(vector_unique_ptr_CoverageRange::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_CoverageRange>::Deserialize_vector_unique_ptr_CoverageRange_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_CoverageRange::op_assign_unique_ptr_vector_unique_ptr_CoverageRange_ref(
            value,
            &raw mut res,
        );
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_d8fe> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_d8fe_ptr(state: *mut DeserializerState, value: *mut unique_ptr_d8fe) -> bool {
        let mut res =
            make_unique_T_712::<vector_unique_ptr_FunctionCoverage>(vector_unique_ptr_FunctionCoverage::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_FunctionCoverage>::Deserialize_vector_unique_ptr_FunctionCoverage_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_d8fe::op_assign_unique_ptr_d8fe_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_61b4> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_61b4_ptr(state: *mut DeserializerState, value: *mut unique_ptr_61b4) -> bool {
        let mut res =
            make_unique_T_712::<vector_unique_ptr_PositionTickInfo>(vector_unique_ptr_PositionTickInfo::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_PositionTickInfo>::Deserialize_vector_unique_ptr_PositionTickInfo_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_61b4::op_assign_unique_ptr_61b4_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_unique_ptr_ProfileNode> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_ProfileNode_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_ProfileNode,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_ProfileNode>(vector_unique_ptr_ProfileNode::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_ProfileNode>::Deserialize_vector_unique_ptr_ProfileNode_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_ProfileNode::op_assign_unique_ptr_vector_unique_ptr_ProfileNode_ref(
            value,
            &raw mut res,
        );
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_unique_ptr_CallArgument> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_CallArgument_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_CallArgument,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_CallArgument>(vector_unique_ptr_CallArgument::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_CallArgument>::Deserialize_vector_unique_ptr_CallArgument_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_CallArgument::op_assign_unique_ptr_vector_unique_ptr_CallArgument_ref(
            value,
            &raw mut res,
        );
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<__Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_CallFrame_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    ) -> bool {
        let mut res =
            make_unique_T_712::<__Cr_vector_unique_ptr_CallFrame_bff3d>(__Cr_vector_unique_ptr_CallFrame_bff3d::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<__Cr_vector_unique_ptr_CallFrame_bff3d>::Deserialize_vector_unique_ptr_CallFrame_ptr(state, res.get()) {
            return false;
        }
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::__Cr_op_assign_unique_ptr_vector_unique_ptr_CallFrame_ref_49184(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_unique_ptr_EntryPreview> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_unique_ptr_EntryPreview_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_unique_ptr_EntryPreview,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_EntryPreview>(vector_unique_ptr_EntryPreview::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_EntryPreview>::Deserialize_vector_unique_ptr_EntryPreview_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_vector_unique_ptr_EntryPreview::op_assign_unique_ptr_vector_unique_ptr_EntryPreview_ref(
            value,
            &raw mut res,
        );
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_1129> {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_1129) -> bool {
        let mut res = make_unique_T_712::<vector_unique_ptr_PropertyPreview>(vector_unique_ptr_PropertyPreview::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_unique_ptr_PropertyPreview>::Deserialize_vector_unique_ptr_PropertyPreview_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_1129::op_assign_unique_ptr_1129_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_f0d27<unique_ptr_vector_String16> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_vector_String16_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_vector_String16,
    ) -> bool {
        let mut res = make_unique_T_712::<vector_String16>(vector_String16::new());
        let _res = rt::guard(&raw mut res);
        if !v8_crdtp_ProtocolTypeTraits_cf943::<vector_String16>::Deserialize_vector_String16_ptr(state, res.get()) {
            return false;
        }
        unique_ptr_vector_String16::op_assign_unique_ptr_vector_String16_ref(value, &raw mut res);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMessage_vtable {
    pub AppendSerialized: unsafe fn(*const DeferredMessage, *mut vector_JsType),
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
pub struct v8_crdtp_ProtocolTypeTraits_2f2eb<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type ProtocolTypeTraits_optional_String16 =
    v8_crdtp_ProtocolTypeTraits_2f2eb<__Cr_optional_695cf<String16, __optional_move_base_String16_0>>;

impl v8_crdtp_ProtocolTypeTraits_2f2eb<__Cr_optional_15d95<bool>> {
    #[inline]
    pub unsafe fn Deserialize_optional_bool_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_optional_15d95<bool>,
    ) -> bool {
        let mut res = false;
        if !ProtocolTypeTraits_bool::Deserialize(state, &raw mut res) {
            return false;
        }
        *value = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_2f2eb<__Cr_optional_15d95<f64>> {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut __Cr_optional_15d95<f64>) -> bool {
        let mut res = 0.0f64;
        if !ProtocolTypeTraits_f64::Deserialize(state, &raw mut res) {
            return false;
        }
        __Cr_optional_15d95::<f64>::__Cr_op_assign_T_23e35(
            value,
            &mut __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(res),
        );
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_2f2eb<__Cr_optional_15d95<i32>> {
    #[inline]
    pub unsafe fn Deserialize_optional_i32_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_optional_15d95<i32>,
    ) -> bool {
        let mut res: i32 = 0;
        if !ProtocolTypeTraits_i32::Deserialize(state, &raw mut res) {
            return false;
        }
        __Cr_optional_15d95::<i32>::__Cr_op_assign_T_23e35(
            value,
            &mut __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res),
        );
        true
    }
}

impl ProtocolTypeTraits_optional_String16 {
    #[inline]
    pub unsafe fn Deserialize_optional_String16_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    ) -> bool {
        rt::local!(res, String16);
        String16::ctor(res);
        let _res = rt::guard(res);
        if !ProtocolTypeTraits_String16::Deserialize(state, res) {
            return false;
        }
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::op_assign_String16_0(value, res);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl DeserializableProtocolObject<Location> {
    #[inline]
    pub unsafe fn v8_crdtp_ReadFrom_vector_u8_f8bb8(bytes: *mut vector_JsType) -> StatusOr<unique_ptr_Location> {
        rt::local!(state, DeserializerState);
        DeserializerState::ctor(state, &mut rt::scoped(vector_JsType::__Cr_new_T_8c437(bytes)).0);
        let _state = rt::guard(state);
        {
            let mut res = Self::v8_crdtp_Deserialize_DeserializerState_ptr_ad33e(state);
            let _res = rt::guard(&raw mut res);
            if res.to_bool() {
                return StatusOr::<unique_ptr_Location>::new(&raw mut res);
            }
        }
        StatusOr::<unique_ptr_Location>::v8_crdtp_new_Status_ref_60d25(DeserializerState::status(state))
    }

    #[inline]
    pub unsafe fn Deserialize_Location_ptr(state: *mut DeserializerState, value: *mut Location) -> bool {
        DeserializerDescriptor::Deserialize(Location::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_ad33e(
        state: *mut DeserializerState,
    ) -> unique_ptr_Location {
        let p_1 = rt::operator_new(size_of::<Location>()) as *mut Location;
        Location::ctor(p_1);
        let mut value = unique_ptr_Location::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_Location_ptr(state, value.get()) {
            return unique_ptr_Location::new(&raw mut value);
        }
        unique_ptr_Location::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<PropertyPreview> {
    #[inline]
    pub unsafe fn v8_crdtp_ReadFrom_vector_u8_14f96(bytes: *mut vector_JsType) -> StatusOr<unique_ptr_PropertyPreview> {
        rt::local!(state, DeserializerState);
        DeserializerState::ctor(state, &mut rt::scoped(vector_JsType::__Cr_new_T_8c437(bytes)).0);
        let _state = rt::guard(state);
        {
            let mut res = Self::v8_crdtp_Deserialize_DeserializerState_ptr_ab1dc(state);
            let _res = rt::guard(&raw mut res);
            if res.to_bool() {
                return StatusOr::<unique_ptr_PropertyPreview>::new(&raw mut res);
            }
        }
        StatusOr::<unique_ptr_PropertyPreview>::v8_crdtp_new_Status_ref_60d25(DeserializerState::status(state))
    }

    #[inline]
    pub unsafe fn Deserialize_PropertyPreview_ptr(state: *mut DeserializerState, value: *mut PropertyPreview) -> bool {
        DeserializerDescriptor::Deserialize(PropertyPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_ab1dc(
        state: *mut DeserializerState,
    ) -> unique_ptr_PropertyPreview {
        let p_1 = rt::operator_new(size_of::<PropertyPreview>()) as *mut PropertyPreview;
        PropertyPreview::ctor(p_1);
        let mut value = unique_ptr_PropertyPreview::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_PropertyPreview_ptr(state, value.get()) {
            return unique_ptr_PropertyPreview::new(&raw mut value);
        }
        unique_ptr_PropertyPreview::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<SearchMatch> {
    /// Short-hand for legacy clients. This would swallow any errors, consider
    /// using ReadFrom.
    #[inline]
    pub unsafe fn v8_crdtp_FromBinary_u8_ptr_usize_c5c3c(
        bytes: *const u8,
        size: usize,
    ) -> __Cr_unique_ptr_SearchMatch_f5056 {
        let p_1 = rt::operator_new(size_of::<SearchMatch>()) as *mut SearchMatch;
        SearchMatch::ctor(p_1);
        let mut value = __Cr_unique_ptr_SearchMatch_f5056::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() =
                DeferredMessage::FromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign::<bool>(ignore_.p(), &Self::Deserialize_SearchMatch_ptr(deserializer, value.get()));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn Deserialize_SearchMatch_ptr(state: *mut DeserializerState, value: *mut SearchMatch) -> bool {
        DeserializerDescriptor::Deserialize(SearchMatch::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<RemoteObject> {
    #[inline]
    pub unsafe fn v8_crdtp_FromBinary_u8_ptr_usize_93f55(
        bytes: *const u8,
        size: usize,
    ) -> __Cr_unique_ptr_RemoteObject_46b3c {
        let p_1 = rt::operator_new(size_of::<RemoteObject>()) as *mut RemoteObject;
        RemoteObject::ctor(p_1);
        let mut value = __Cr_unique_ptr_RemoteObject_46b3c::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() =
                DeferredMessage::FromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign::<bool>(ignore_.p(), &Self::Deserialize_RemoteObject_ptr(deserializer, value.get()));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn Deserialize_RemoteObject_ptr(state: *mut DeserializerState, value: *mut RemoteObject) -> bool {
        DeserializerDescriptor::Deserialize(RemoteObject::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_006ae(
        state: *mut DeserializerState,
    ) -> __Cr_unique_ptr_RemoteObject_46b3c {
        let p_1 = rt::operator_new(size_of::<RemoteObject>()) as *mut RemoteObject;
        RemoteObject::ctor(p_1);
        let mut value = __Cr_unique_ptr_RemoteObject_46b3c::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_RemoteObject_ptr(state, value.get()) {
            return __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut value);
        }
        __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<StackTrace> {
    #[inline]
    pub unsafe fn v8_crdtp_FromBinary_u8_ptr_usize_3b352(
        bytes: *const u8,
        size: usize,
    ) -> __Cr_unique_ptr_StackTrace_d8333 {
        let mut value = __Cr_unique_ptr_StackTrace_d8333::new_165(rt::new_at(
            rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
            StackTrace::new(),
        ));
        let _value = rt::guard(&raw mut value);
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() =
                DeferredMessage::FromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign::<bool>(ignore_.p(), &Self::Deserialize_StackTrace_ptr(deserializer, value.get()));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn Deserialize_StackTrace_ptr(state: *mut DeserializerState, value: *mut StackTrace) -> bool {
        DeserializerDescriptor::Deserialize(StackTrace::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_334a9(
        state: *mut DeserializerState,
    ) -> __Cr_unique_ptr_StackTrace_d8333 {
        let mut value = __Cr_unique_ptr_StackTrace_d8333::new_165(rt::new_at(
            rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
            StackTrace::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_StackTrace_ptr(state, value.get()) {
            return __Cr_unique_ptr_StackTrace_d8333::new(&raw mut value);
        }
        __Cr_unique_ptr_StackTrace_d8333::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<StackTraceId> {
    #[inline]
    pub unsafe fn v8_crdtp_FromBinary_u8_ptr_usize_9ccab(
        bytes: *const u8,
        size: usize,
    ) -> __Cr_unique_ptr_StackTraceId_8b5b0 {
        let p_1 = rt::operator_new(size_of::<StackTraceId>()) as *mut StackTraceId;
        StackTraceId::ctor(p_1);
        let mut value = __Cr_unique_ptr_StackTraceId_8b5b0::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() =
                DeferredMessage::FromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign::<bool>(ignore_.p(), &Self::Deserialize_StackTraceId_ptr(deserializer, value.get()));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn Deserialize_StackTraceId_ptr(state: *mut DeserializerState, value: *mut StackTraceId) -> bool {
        DeserializerDescriptor::Deserialize(StackTraceId::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_e648c(
        state: *mut DeserializerState,
    ) -> __Cr_unique_ptr_StackTraceId_8b5b0 {
        let p_1 = rt::operator_new(size_of::<StackTraceId>()) as *mut StackTraceId;
        StackTraceId::ctor(p_1);
        let mut value = __Cr_unique_ptr_StackTraceId_8b5b0::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_StackTraceId_ptr(state, value.get()) {
            return __Cr_unique_ptr_StackTraceId_8b5b0::new(&raw mut value);
        }
        __Cr_unique_ptr_StackTraceId_8b5b0::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<Domain> {
    #[inline]
    pub unsafe fn v8_crdtp_FromBinary_u8_ptr_usize_841bf(
        bytes: *const u8,
        size: usize,
    ) -> __Cr_unique_ptr_Domain_886c1 {
        let p_1 = rt::operator_new(size_of::<Domain>()) as *mut Domain;
        Domain::ctor(p_1);
        let mut value = __Cr_unique_ptr_Domain_886c1::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_3, unique_ptr_DeferredMessage);
            *t_3.p() =
                DeferredMessage::FromSpan(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(bytes, size));
            let this_2 = (*t_3.live()).op_arrow() as *const DeferredMessage;
            ((**(this_2 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_2);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::op_assign::<bool>(ignore_.p(), &Self::Deserialize_Domain_ptr(deserializer, value.get()));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn Deserialize_Domain_ptr(state: *mut DeserializerState, value: *mut Domain) -> bool {
        DeserializerDescriptor::Deserialize(Domain::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<continueToLocationParams> {
    #[inline]
    pub unsafe fn Deserialize_continueToLocationParams_ptr(
        state: *mut DeserializerState,
        value: *mut continueToLocationParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            continueToLocationParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<disassembleWasmModuleParams> {
    #[inline]
    pub unsafe fn Deserialize_disassembleWasmModuleParams_ptr(
        state: *mut DeserializerState,
        value: *mut disassembleWasmModuleParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            disassembleWasmModuleParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<enableParams> {
    #[inline]
    pub unsafe fn Deserialize_enableParams_ptr(state: *mut DeserializerState, value: *mut enableParams) -> bool {
        DeserializerDescriptor::Deserialize(enableParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<evaluateOnCallFrameParams> {
    #[inline]
    pub unsafe fn Deserialize_evaluateOnCallFrameParams_ptr(
        state: *mut DeserializerState,
        value: *mut evaluateOnCallFrameParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            evaluateOnCallFrameParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<getPossibleBreakpointsParams> {
    #[inline]
    pub unsafe fn Deserialize_getPossibleBreakpointsParams_ptr(
        state: *mut DeserializerState,
        value: *mut getPossibleBreakpointsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getPossibleBreakpointsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<getScriptSourceParams> {
    #[inline]
    pub unsafe fn Deserialize_getScriptSourceParams_ptr(
        state: *mut DeserializerState,
        value: *mut getScriptSourceParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getScriptSourceParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<getStackTraceParams> {
    #[inline]
    pub unsafe fn Deserialize_getStackTraceParams_ptr(
        state: *mut DeserializerState,
        value: *mut getStackTraceParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getStackTraceParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<getWasmBytecodeParams> {
    #[inline]
    pub unsafe fn Deserialize_getWasmBytecodeParams_ptr(
        state: *mut DeserializerState,
        value: *mut getWasmBytecodeParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getWasmBytecodeParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<nextWasmDisassemblyChunkParams> {
    #[inline]
    pub unsafe fn Deserialize_nextWasmDisassemblyChunkParams_ptr(
        state: *mut DeserializerState,
        value: *mut nextWasmDisassemblyChunkParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            nextWasmDisassemblyChunkParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<pauseOnAsyncCallParams> {
    #[inline]
    pub unsafe fn Deserialize_pauseOnAsyncCallParams_ptr(
        state: *mut DeserializerState,
        value: *mut pauseOnAsyncCallParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            pauseOnAsyncCallParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<removeBreakpointParams> {
    #[inline]
    pub unsafe fn Deserialize_removeBreakpointParams_ptr(
        state: *mut DeserializerState,
        value: *mut removeBreakpointParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            removeBreakpointParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<restartFrameParams> {
    #[inline]
    pub unsafe fn Deserialize_restartFrameParams_ptr(
        state: *mut DeserializerState,
        value: *mut restartFrameParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            restartFrameParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<resumeParams> {
    #[inline]
    pub unsafe fn Deserialize_resumeParams_ptr(state: *mut DeserializerState, value: *mut resumeParams) -> bool {
        DeserializerDescriptor::Deserialize(resumeParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<searchInContentParams> {
    #[inline]
    pub unsafe fn Deserialize_searchInContentParams_ptr(
        state: *mut DeserializerState,
        value: *mut searchInContentParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            searchInContentParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setAsyncCallStackDepthParams> {
    #[inline]
    pub unsafe fn Deserialize_setAsyncCallStackDepthParams_ptr(
        state: *mut DeserializerState,
        value: *mut setAsyncCallStackDepthParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setAsyncCallStackDepthParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setBlackboxExecutionContextsParams> {
    #[inline]
    pub unsafe fn Deserialize_setBlackboxExecutionContextsParams_ptr(
        state: *mut DeserializerState,
        value: *mut setBlackboxExecutionContextsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setBlackboxExecutionContextsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setBlackboxPatternsParams> {
    #[inline]
    pub unsafe fn Deserialize_setBlackboxPatternsParams_ptr(
        state: *mut DeserializerState,
        value: *mut setBlackboxPatternsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setBlackboxPatternsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setBlackboxedRangesParams> {
    #[inline]
    pub unsafe fn Deserialize_setBlackboxedRangesParams_ptr(
        state: *mut DeserializerState,
        value: *mut setBlackboxedRangesParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setBlackboxedRangesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setBreakpointByUrlParams> {
    #[inline]
    pub unsafe fn Deserialize_setBreakpointByUrlParams_ptr(
        state: *mut DeserializerState,
        value: *mut setBreakpointByUrlParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointByUrlParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setBreakpointOnFunctionCallParams> {
    #[inline]
    pub unsafe fn Deserialize_setBreakpointOnFunctionCallParams_ptr(
        state: *mut DeserializerState,
        value: *mut setBreakpointOnFunctionCallParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointOnFunctionCallParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setBreakpointParams> {
    #[inline]
    pub unsafe fn Deserialize_setBreakpointParams_ptr(
        state: *mut DeserializerState,
        value: *mut setBreakpointParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setBreakpointsActiveParams> {
    #[inline]
    pub unsafe fn Deserialize_setBreakpointsActiveParams_ptr(
        state: *mut DeserializerState,
        value: *mut setBreakpointsActiveParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setBreakpointsActiveParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setInstrumentationBreakpointParams> {
    #[inline]
    pub unsafe fn Deserialize_setInstrumentationBreakpointParams_ptr(
        state: *mut DeserializerState,
        value: *mut setInstrumentationBreakpointParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setInstrumentationBreakpointParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setPauseOnExceptionsParams> {
    #[inline]
    pub unsafe fn Deserialize_setPauseOnExceptionsParams_ptr(
        state: *mut DeserializerState,
        value: *mut setPauseOnExceptionsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setPauseOnExceptionsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setReturnValueParams> {
    #[inline]
    pub unsafe fn Deserialize_setReturnValueParams_ptr(
        state: *mut DeserializerState,
        value: *mut setReturnValueParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setReturnValueParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setScriptSourceParams> {
    #[inline]
    pub unsafe fn Deserialize_setScriptSourceParams_ptr(
        state: *mut DeserializerState,
        value: *mut setScriptSourceParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setScriptSourceParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setSkipAllPausesParams> {
    #[inline]
    pub unsafe fn Deserialize_setSkipAllPausesParams_ptr(
        state: *mut DeserializerState,
        value: *mut setSkipAllPausesParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setSkipAllPausesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<setVariableValueParams> {
    #[inline]
    pub unsafe fn Deserialize_setVariableValueParams_ptr(
        state: *mut DeserializerState,
        value: *mut setVariableValueParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setVariableValueParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<stepIntoParams> {
    #[inline]
    pub unsafe fn Deserialize_stepIntoParams_ptr(state: *mut DeserializerState, value: *mut stepIntoParams) -> bool {
        DeserializerDescriptor::Deserialize(stepIntoParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<stepOverParams> {
    #[inline]
    pub unsafe fn Deserialize_stepOverParams_ptr(state: *mut DeserializerState, value: *mut stepOverParams) -> bool {
        DeserializerDescriptor::Deserialize(stepOverParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<LocationRange> {
    #[inline]
    pub unsafe fn Deserialize_LocationRange_ptr(state: *mut DeserializerState, value: *mut LocationRange) -> bool {
        DeserializerDescriptor::Deserialize(LocationRange::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_7b8f7(
        state: *mut DeserializerState,
    ) -> unique_ptr_LocationRange {
        let p_1 = rt::operator_new(size_of::<LocationRange>()) as *mut LocationRange;
        LocationRange::ctor(p_1);
        let mut value = unique_ptr_LocationRange::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_LocationRange_ptr(state, value.get()) {
            return unique_ptr_LocationRange::new(&raw mut value);
        }
        unique_ptr_LocationRange::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<Scope> {
    #[inline]
    pub unsafe fn Deserialize_Scope_ptr(state: *mut DeserializerState, value: *mut Scope) -> bool {
        DeserializerDescriptor::Deserialize(Scope::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_2e9b8(state: *mut DeserializerState) -> unique_ptr_Scope {
        let p_1 = rt::operator_new(size_of::<Scope>()) as *mut Scope;
        Scope::ctor(p_1);
        let mut value = unique_ptr_Scope::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_Scope_ptr(state, value.get()) {
            return unique_ptr_Scope::new(&raw mut value);
        }
        unique_ptr_Scope::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<ScriptPosition> {
    #[inline]
    pub unsafe fn Deserialize_ScriptPosition_ptr(state: *mut DeserializerState, value: *mut ScriptPosition) -> bool {
        DeserializerDescriptor::Deserialize(ScriptPosition::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_86dbe(
        state: *mut DeserializerState,
    ) -> unique_ptr_ScriptPosition {
        let mut value = unique_ptr_ScriptPosition::new_165(rt::new_at(
            rt::operator_new(size_of::<ScriptPosition>()) as *mut ScriptPosition,
            ScriptPosition::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_ScriptPosition_ptr(state, value.get()) {
            return unique_ptr_ScriptPosition::new(&raw mut value);
        }
        unique_ptr_ScriptPosition::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<addInspectedHeapObjectParams> {
    #[inline]
    pub unsafe fn Deserialize_addInspectedHeapObjectParams_ptr(
        state: *mut DeserializerState,
        value: *mut addInspectedHeapObjectParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            addInspectedHeapObjectParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<getHeapObjectIdParams> {
    #[inline]
    pub unsafe fn Deserialize_getHeapObjectIdParams_ptr(
        state: *mut DeserializerState,
        value: *mut getHeapObjectIdParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getHeapObjectIdParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<getObjectByHeapObjectIdParams> {
    #[inline]
    pub unsafe fn Deserialize_getObjectByHeapObjectIdParams_ptr(
        state: *mut DeserializerState,
        value: *mut getObjectByHeapObjectIdParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getObjectByHeapObjectIdParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<startSamplingParams> {
    #[inline]
    pub unsafe fn Deserialize_startSamplingParams_ptr(
        state: *mut DeserializerState,
        value: *mut startSamplingParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            startSamplingParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<startTrackingHeapObjectsParams> {
    #[inline]
    pub unsafe fn Deserialize_startTrackingHeapObjectsParams_ptr(
        state: *mut DeserializerState,
        value: *mut startTrackingHeapObjectsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            startTrackingHeapObjectsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<stopTrackingHeapObjectsParams> {
    #[inline]
    pub unsafe fn Deserialize_stopTrackingHeapObjectsParams_ptr(
        state: *mut DeserializerState,
        value: *mut stopTrackingHeapObjectsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            stopTrackingHeapObjectsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<takeHeapSnapshotParams> {
    #[inline]
    pub unsafe fn Deserialize_takeHeapSnapshotParams_ptr(
        state: *mut DeserializerState,
        value: *mut takeHeapSnapshotParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            takeHeapSnapshotParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<SamplingHeapProfileNode> {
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

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_414c4(
        state: *mut DeserializerState,
    ) -> unique_ptr_SamplingHeapProfileNode {
        let mut value = unique_ptr_SamplingHeapProfileNode::new_165(rt::new_at(
            rt::operator_new(size_of::<SamplingHeapProfileNode>()) as *mut SamplingHeapProfileNode,
            SamplingHeapProfileNode::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_SamplingHeapProfileNode_ptr(state, value.get()) {
            return unique_ptr_SamplingHeapProfileNode::new(&raw mut value);
        }
        unique_ptr_SamplingHeapProfileNode::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<SamplingHeapProfileSample> {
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

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_81719(
        state: *mut DeserializerState,
    ) -> unique_ptr_SamplingHeapProfileSample {
        let mut value = unique_ptr_SamplingHeapProfileSample::new_165(rt::new_at(
            rt::operator_new(size_of::<SamplingHeapProfileSample>()) as *mut SamplingHeapProfileSample,
            SamplingHeapProfileSample::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_SamplingHeapProfileSample_ptr(state, value.get()) {
            return unique_ptr_SamplingHeapProfileSample::new(&raw mut value);
        }
        unique_ptr_SamplingHeapProfileSample::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<setSamplingIntervalParams> {
    #[inline]
    pub unsafe fn Deserialize_setSamplingIntervalParams_ptr(
        state: *mut DeserializerState,
        value: *mut setSamplingIntervalParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setSamplingIntervalParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<startPreciseCoverageParams> {
    #[inline]
    pub unsafe fn Deserialize_startPreciseCoverageParams_ptr(
        state: *mut DeserializerState,
        value: *mut startPreciseCoverageParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            startPreciseCoverageParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<CoverageRange> {
    #[inline]
    pub unsafe fn Deserialize_CoverageRange_ptr(state: *mut DeserializerState, value: *mut CoverageRange) -> bool {
        DeserializerDescriptor::Deserialize(CoverageRange::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_aa627(
        state: *mut DeserializerState,
    ) -> unique_ptr_CoverageRange {
        let mut value = unique_ptr_CoverageRange::new_165(rt::new_at(
            rt::operator_new(size_of::<CoverageRange>()) as *mut CoverageRange,
            CoverageRange::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CoverageRange_ptr(state, value.get()) {
            return unique_ptr_CoverageRange::new(&raw mut value);
        }
        unique_ptr_CoverageRange::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<FunctionCoverage> {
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

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_d6f67(
        state: *mut DeserializerState,
    ) -> unique_ptr_FunctionCoverage {
        let p_1 = rt::operator_new(size_of::<FunctionCoverage>()) as *mut FunctionCoverage;
        FunctionCoverage::ctor(p_1);
        let mut value = unique_ptr_FunctionCoverage::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_FunctionCoverage_ptr(state, value.get()) {
            return unique_ptr_FunctionCoverage::new(&raw mut value);
        }
        unique_ptr_FunctionCoverage::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<PositionTickInfo> {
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

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_7ca1f(
        state: *mut DeserializerState,
    ) -> unique_ptr_PositionTickInfo {
        let mut value = unique_ptr_PositionTickInfo::new_165(rt::new_at(
            rt::operator_new(size_of::<PositionTickInfo>()) as *mut PositionTickInfo,
            PositionTickInfo::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_PositionTickInfo_ptr(state, value.get()) {
            return unique_ptr_PositionTickInfo::new(&raw mut value);
        }
        unique_ptr_PositionTickInfo::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<ProfileNode> {
    #[inline]
    pub unsafe fn Deserialize_ProfileNode_ptr(state: *mut DeserializerState, value: *mut ProfileNode) -> bool {
        DeserializerDescriptor::Deserialize(ProfileNode::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_81c07(
        state: *mut DeserializerState,
    ) -> unique_ptr_ProfileNode {
        let p_1 = rt::operator_new(size_of::<ProfileNode>()) as *mut ProfileNode;
        ProfileNode::ctor(p_1);
        let mut value = unique_ptr_ProfileNode::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_ProfileNode_ptr(state, value.get()) {
            return unique_ptr_ProfileNode::new(&raw mut value);
        }
        unique_ptr_ProfileNode::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<addBindingParams> {
    #[inline]
    pub unsafe fn Deserialize_addBindingParams_ptr(
        state: *mut DeserializerState,
        value: *mut addBindingParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            addBindingParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<awaitPromiseParams> {
    #[inline]
    pub unsafe fn Deserialize_awaitPromiseParams_ptr(
        state: *mut DeserializerState,
        value: *mut awaitPromiseParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            awaitPromiseParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<callFunctionOnParams> {
    #[inline]
    pub unsafe fn Deserialize_callFunctionOnParams_ptr(
        state: *mut DeserializerState,
        value: *mut callFunctionOnParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            callFunctionOnParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<compileScriptParams> {
    #[inline]
    pub unsafe fn Deserialize_compileScriptParams_ptr(
        state: *mut DeserializerState,
        value: *mut compileScriptParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            compileScriptParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<evaluateParams> {
    #[inline]
    pub unsafe fn Deserialize_evaluateParams_ptr(state: *mut DeserializerState, value: *mut evaluateParams) -> bool {
        DeserializerDescriptor::Deserialize(evaluateParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<getExceptionDetailsParams> {
    #[inline]
    pub unsafe fn Deserialize_getExceptionDetailsParams_ptr(
        state: *mut DeserializerState,
        value: *mut getExceptionDetailsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getExceptionDetailsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<getPropertiesParams> {
    #[inline]
    pub unsafe fn Deserialize_getPropertiesParams_ptr(
        state: *mut DeserializerState,
        value: *mut getPropertiesParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            getPropertiesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<globalLexicalScopeNamesParams> {
    #[inline]
    pub unsafe fn Deserialize_globalLexicalScopeNamesParams_ptr(
        state: *mut DeserializerState,
        value: *mut globalLexicalScopeNamesParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            globalLexicalScopeNamesParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<queryObjectsParams> {
    #[inline]
    pub unsafe fn Deserialize_queryObjectsParams_ptr(
        state: *mut DeserializerState,
        value: *mut queryObjectsParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            queryObjectsParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<releaseObjectGroupParams> {
    #[inline]
    pub unsafe fn Deserialize_releaseObjectGroupParams_ptr(
        state: *mut DeserializerState,
        value: *mut releaseObjectGroupParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            releaseObjectGroupParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<releaseObjectParams> {
    #[inline]
    pub unsafe fn Deserialize_releaseObjectParams_ptr(
        state: *mut DeserializerState,
        value: *mut releaseObjectParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            releaseObjectParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<removeBindingParams> {
    #[inline]
    pub unsafe fn Deserialize_removeBindingParams_ptr(
        state: *mut DeserializerState,
        value: *mut removeBindingParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            removeBindingParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<runScriptParams> {
    #[inline]
    pub unsafe fn Deserialize_runScriptParams_ptr(state: *mut DeserializerState, value: *mut runScriptParams) -> bool {
        DeserializerDescriptor::Deserialize(runScriptParams::deserializer_descriptor(), state, value as *mut rt::c_void)
    }
}

impl DeserializableProtocolObject<setCustomObjectFormatterEnabledParams> {
    #[inline]
    pub unsafe fn Deserialize_setCustomObjectFormatterEnabledParams_ptr(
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

impl DeserializableProtocolObject<setMaxCallStackSizeToCaptureParams> {
    #[inline]
    pub unsafe fn Deserialize_setMaxCallStackSizeToCaptureParams_ptr(
        state: *mut DeserializerState,
        value: *mut setMaxCallStackSizeToCaptureParams,
    ) -> bool {
        DeserializerDescriptor::Deserialize(
            setMaxCallStackSizeToCaptureParams::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }
}

impl DeserializableProtocolObject<CallArgument> {
    #[inline]
    pub unsafe fn Deserialize_CallArgument_ptr(state: *mut DeserializerState, value: *mut CallArgument) -> bool {
        DeserializerDescriptor::Deserialize(CallArgument::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_5a4aa(
        state: *mut DeserializerState,
    ) -> unique_ptr_CallArgument {
        let mut value = unique_ptr_CallArgument::new_165(rt::new_at(
            rt::operator_new(size_of::<CallArgument>()) as *mut CallArgument,
            CallArgument::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CallArgument_ptr(state, value.get()) {
            return unique_ptr_CallArgument::new(&raw mut value);
        }
        unique_ptr_CallArgument::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<CallFrame> {
    #[inline]
    pub unsafe fn Deserialize_CallFrame_ptr(state: *mut DeserializerState, value: *mut CallFrame) -> bool {
        DeserializerDescriptor::Deserialize(CallFrame::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_fd3d2(
        state: *mut DeserializerState,
    ) -> __Cr_unique_ptr_CallFrame_2b440 {
        let p_1 = rt::operator_new(size_of::<CallFrame>()) as *mut CallFrame;
        CallFrame::ctor(p_1);
        let mut value = __Cr_unique_ptr_CallFrame_2b440::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CallFrame_ptr(state, value.get()) {
            return __Cr_unique_ptr_CallFrame_2b440::new(&raw mut value);
        }
        __Cr_unique_ptr_CallFrame_2b440::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<CustomPreview> {
    #[inline]
    pub unsafe fn Deserialize_CustomPreview_ptr(state: *mut DeserializerState, value: *mut CustomPreview) -> bool {
        DeserializerDescriptor::Deserialize(CustomPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_74891(
        state: *mut DeserializerState,
    ) -> unique_ptr_CustomPreview {
        let p_1 = rt::operator_new(size_of::<CustomPreview>()) as *mut CustomPreview;
        CustomPreview::ctor(p_1);
        let mut value = unique_ptr_CustomPreview::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_CustomPreview_ptr(state, value.get()) {
            return unique_ptr_CustomPreview::new(&raw mut value);
        }
        unique_ptr_CustomPreview::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<DeepSerializedValue> {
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

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_1c4a6(
        state: *mut DeserializerState,
    ) -> __Cr_unique_ptr_DeepSerializedValue_2f7ec {
        let p_1 = rt::operator_new(size_of::<DeepSerializedValue>()) as *mut DeepSerializedValue;
        DeepSerializedValue::ctor(p_1);
        let mut value = __Cr_unique_ptr_DeepSerializedValue_2f7ec::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_DeepSerializedValue_ptr(state, value.get()) {
            return __Cr_unique_ptr_DeepSerializedValue_2f7ec::new(&raw mut value);
        }
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<EntryPreview> {
    #[inline]
    pub unsafe fn Deserialize_EntryPreview_ptr(state: *mut DeserializerState, value: *mut EntryPreview) -> bool {
        DeserializerDescriptor::Deserialize(EntryPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_75e47(
        state: *mut DeserializerState,
    ) -> unique_ptr_EntryPreview {
        let mut value = unique_ptr_EntryPreview::new_165(rt::new_at(
            rt::operator_new(size_of::<EntryPreview>()) as *mut EntryPreview,
            EntryPreview::new(),
        ));
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_EntryPreview_ptr(state, value.get()) {
            return unique_ptr_EntryPreview::new(&raw mut value);
        }
        unique_ptr_EntryPreview::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<ObjectPreview> {
    #[inline]
    pub unsafe fn Deserialize_ObjectPreview_ptr(state: *mut DeserializerState, value: *mut ObjectPreview) -> bool {
        DeserializerDescriptor::Deserialize(ObjectPreview::deserializer_descriptor(), state, value as *mut rt::c_void)
    }

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_b3174(
        state: *mut DeserializerState,
    ) -> unique_ptr_ObjectPreview {
        let p_1 = rt::operator_new(size_of::<ObjectPreview>()) as *mut ObjectPreview;
        ObjectPreview::ctor(p_1);
        let mut value = unique_ptr_ObjectPreview::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_ObjectPreview_ptr(state, value.get()) {
            return unique_ptr_ObjectPreview::new(&raw mut value);
        }
        unique_ptr_ObjectPreview::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<SerializationOptions> {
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

    #[inline]
    pub unsafe fn v8_crdtp_Deserialize_DeserializerState_ptr_f134d(
        state: *mut DeserializerState,
    ) -> unique_ptr_SerializationOptions {
        let p_1 = rt::operator_new(size_of::<SerializationOptions>()) as *mut SerializationOptions;
        SerializationOptions::ctor(p_1);
        let mut value = unique_ptr_SerializationOptions::new_165(p_1);
        let _value = rt::guard(&raw mut value);
        if Self::Deserialize_SerializationOptions_ptr(state, value.get()) {
            return unique_ptr_SerializationOptions::new(&raw mut value);
        }
        unique_ptr_SerializationOptions::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_vtable<T> {
    pub AppendSerialized: unsafe fn(*const ProtocolObject<T>, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ProtocolObject<T>),
    pub delete: unsafe fn(*mut ProtocolObject<T>),
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject<T> {
    pub base: Serializable,
    pub _of: std::marker::PhantomData<T>,
}

pub static ProtocolObject_ConsoleMessage_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<ConsoleMessage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<ConsoleMessage> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ConsoleMessage>::v8_crdtp_dtor_4bfa3,
            delete: |p0| unsafe {
                ProtocolObject::<ConsoleMessage>::v8_crdtp_dtor_4bfa3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<ConsoleMessage> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_4bfa3(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_dd6cf() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ConsoleMessage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_BreakLocation_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<BreakLocation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<BreakLocation> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<BreakLocation>::v8_crdtp_dtor_77e1d,
            delete: |p0| unsafe {
                ProtocolObject::<BreakLocation>::v8_crdtp_dtor_77e1d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<BreakLocation> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_77e1d(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_c01e1() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_BreakLocation_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static v8_crdtp_ProtocolObject_CallFrame_VTABLE_1b2e3: rt::Const<(
    rt::VTable<ProtocolObject_vtable<crate::gen_::src::inspector::protocol::Debugger::CallFrame>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<crate::gen_::src::inspector::protocol::Debugger::CallFrame> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<crate::gen_::src::inspector::protocol::Debugger::CallFrame>::v8_crdtp_dtor_45b8f,
        delete: |p0| unsafe {
            ProtocolObject::<crate::gen_::src::inspector::protocol::Debugger::CallFrame>::v8_crdtp_dtor_45b8f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<crate::gen_::src::inspector::protocol::Debugger::CallFrame> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_45b8f(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_ee33f() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const v8_crdtp_ProtocolObject_CallFrame_VTABLE_1b2e3.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_DebugSymbols_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<DebugSymbols>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<DebugSymbols> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<DebugSymbols>::v8_crdtp_dtor_4ec2d,
            delete: |p0| unsafe {
                ProtocolObject::<DebugSymbols>::v8_crdtp_dtor_4ec2d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<DebugSymbols> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_4ec2d(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_e377d() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_DebugSymbols_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_Location_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<Location>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<Location> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Location>::v8_crdtp_dtor_c4337,
            delete: |p0| unsafe {
                ProtocolObject::<Location>::v8_crdtp_dtor_c4337(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<Location> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_c4337(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_Clone__const_ff129(this: *const Self) -> unique_ptr_Location {
        let mut serialized = vector_JsType::new();
        let _serialized = rt::guard(&raw mut serialized);
        Location::AppendSerialized(this as *const Location, &raw mut serialized);
        unique_ptr_Location::new(StatusOr::<unique_ptr_Location>::v8_crdtp_value_88c0d(
            &mut rt::scoped(DeserializableProtocolObject::<Location>::v8_crdtp_ReadFrom_vector_u8_f8bb8(
                &mut rt::scoped(vector_JsType::__Cr_new_T_8c437(&raw mut serialized)).0,
            ))
            .0,
        ))
    }

    #[inline]
    pub unsafe fn v8_crdtp_new_a06d8() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_Location_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_LocationRange_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<LocationRange>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<LocationRange> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<LocationRange>::v8_crdtp_dtor_98f8c,
            delete: |p0| unsafe {
                ProtocolObject::<LocationRange>::v8_crdtp_dtor_98f8c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<LocationRange> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_98f8c(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_aef5d() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_LocationRange_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_ResolvedBreakpoint_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<ResolvedBreakpoint>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<ResolvedBreakpoint> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<ResolvedBreakpoint>::v8_crdtp_dtor_27d93,
        delete: |p0| unsafe {
            ProtocolObject::<ResolvedBreakpoint>::v8_crdtp_dtor_27d93(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_27d93(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_5aa69() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ResolvedBreakpoint_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_Scope_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<Scope>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<Scope> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Scope>::v8_crdtp_dtor_9f701,
            delete: |p0| unsafe {
                ProtocolObject::<Scope>::v8_crdtp_dtor_9f701(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<Scope> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_9f701(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_875b6() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_Scope_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_ScriptPosition_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<ScriptPosition>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<ScriptPosition> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ScriptPosition>::v8_crdtp_dtor_6cf8e,
            delete: |p0| unsafe {
                ProtocolObject::<ScriptPosition>::v8_crdtp_dtor_6cf8e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<ScriptPosition> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_6cf8e(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_57f9a() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ScriptPosition_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_SearchMatch_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<SearchMatch>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<SearchMatch> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<SearchMatch>::v8_crdtp_dtor_b1e77,
            delete: |p0| unsafe {
                ProtocolObject::<SearchMatch>::v8_crdtp_dtor_b1e77(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<SearchMatch> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_b1e77(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_2987a() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_SearchMatch_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_WasmDisassemblyChunk_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<WasmDisassemblyChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<WasmDisassemblyChunk> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<WasmDisassemblyChunk>::v8_crdtp_dtor_5319f,
        delete: |p0| unsafe {
            ProtocolObject::<WasmDisassemblyChunk>::v8_crdtp_dtor_5319f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<WasmDisassemblyChunk> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_5319f(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_c73e1() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_WasmDisassemblyChunk_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_SamplingHeapProfile_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<SamplingHeapProfile>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<SamplingHeapProfile> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SamplingHeapProfile>::v8_crdtp_dtor_e1a29,
        delete: |p0| unsafe {
            ProtocolObject::<SamplingHeapProfile>::v8_crdtp_dtor_e1a29(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<SamplingHeapProfile> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_e1a29(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_4db0d() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_SamplingHeapProfile_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_SamplingHeapProfileNode_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<SamplingHeapProfileNode>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<SamplingHeapProfileNode> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SamplingHeapProfileNode>::v8_crdtp_dtor_fb759,
        delete: |p0| unsafe {
            ProtocolObject::<SamplingHeapProfileNode>::v8_crdtp_dtor_fb759(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_fb759(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_2b9ba() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_SamplingHeapProfileNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_SamplingHeapProfileSample_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<SamplingHeapProfileSample>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<SamplingHeapProfileSample> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SamplingHeapProfileSample>::v8_crdtp_dtor_c2782,
        delete: |p0| unsafe {
            ProtocolObject::<SamplingHeapProfileSample>::v8_crdtp_dtor_c2782(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_c2782(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_66141() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_SamplingHeapProfileSample_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_CoverageRange_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<CoverageRange>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<CoverageRange> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CoverageRange>::v8_crdtp_dtor_e10cb,
            delete: |p0| unsafe {
                ProtocolObject::<CoverageRange>::v8_crdtp_dtor_e10cb(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<CoverageRange> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_e10cb(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_b52d5() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_CoverageRange_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_FunctionCoverage_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<FunctionCoverage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<FunctionCoverage> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<FunctionCoverage>::v8_crdtp_dtor_95ba6,
            delete: |p0| unsafe {
                ProtocolObject::<FunctionCoverage>::v8_crdtp_dtor_95ba6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<FunctionCoverage> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_95ba6(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_d98bb() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_FunctionCoverage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_PositionTickInfo_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<PositionTickInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<PositionTickInfo> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<PositionTickInfo>::v8_crdtp_dtor_2f726,
            delete: |p0| unsafe {
                ProtocolObject::<PositionTickInfo>::v8_crdtp_dtor_2f726(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<PositionTickInfo> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_2f726(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_34d0b() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_PositionTickInfo_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_Profile_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<Profile>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<Profile> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Profile>::v8_crdtp_dtor_5b04a,
            delete: |p0| unsafe {
                ProtocolObject::<Profile>::v8_crdtp_dtor_5b04a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<Profile> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_5b04a(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_30d13() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_Profile_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_ProfileNode_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<ProfileNode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<ProfileNode> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ProfileNode>::v8_crdtp_dtor_5c483,
            delete: |p0| unsafe {
                ProtocolObject::<ProfileNode>::v8_crdtp_dtor_5c483(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<ProfileNode> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_5c483(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_ed798() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ProfileNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_ScriptCoverage_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<ScriptCoverage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<ScriptCoverage> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ScriptCoverage>::v8_crdtp_dtor_e55a1,
            delete: |p0| unsafe {
                ProtocolObject::<ScriptCoverage>::v8_crdtp_dtor_e55a1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<ScriptCoverage> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_e55a1(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_3c479() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ScriptCoverage_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_CallArgument_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<CallArgument>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<CallArgument> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CallArgument>::v8_crdtp_dtor_61a2b,
            delete: |p0| unsafe {
                ProtocolObject::<CallArgument>::v8_crdtp_dtor_61a2b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<CallArgument> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_61a2b(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_4de5b() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_CallArgument_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static v8_crdtp_ProtocolObject_CallFrame_VTABLE_3c9a9: rt::Const<(rt::VTable<ProtocolObject_vtable<CallFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<CallFrame> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CallFrame>::v8_crdtp_dtor_1a9c0,
            delete: |p0| unsafe {
                ProtocolObject::<CallFrame>::v8_crdtp_dtor_1a9c0(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<CallFrame> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_1a9c0(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_a411d() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const v8_crdtp_ProtocolObject_CallFrame_VTABLE_3c9a9.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_CustomPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<CustomPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<CustomPreview> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CustomPreview>::v8_crdtp_dtor_fc412,
            delete: |p0| unsafe {
                ProtocolObject::<CustomPreview>::v8_crdtp_dtor_fc412(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<CustomPreview> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_fc412(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_dc40f() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_CustomPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_DeepSerializedValue_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<DeepSerializedValue>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<DeepSerializedValue> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<DeepSerializedValue>::v8_crdtp_dtor_2c09e,
        delete: |p0| unsafe {
            ProtocolObject::<DeepSerializedValue>::v8_crdtp_dtor_2c09e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<DeepSerializedValue> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_2c09e(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_824a1() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_DeepSerializedValue_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_EntryPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<EntryPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<EntryPreview> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<EntryPreview>::v8_crdtp_dtor_5205a,
            delete: |p0| unsafe {
                ProtocolObject::<EntryPreview>::v8_crdtp_dtor_5205a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<EntryPreview> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_5205a(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_aa4b3() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_EntryPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_ExceptionDetails_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<ExceptionDetails>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<ExceptionDetails> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ExceptionDetails>::v8_crdtp_dtor_5614c,
            delete: |p0| unsafe {
                ProtocolObject::<ExceptionDetails>::v8_crdtp_dtor_5614c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<ExceptionDetails> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_5614c(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_a1293() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ExceptionDetails_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_ExecutionContextDescription_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<ExecutionContextDescription>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<ExecutionContextDescription> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<ExecutionContextDescription>::v8_crdtp_dtor_96130,
        delete: |p0| unsafe {
            ProtocolObject::<ExecutionContextDescription>::v8_crdtp_dtor_96130(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<ExecutionContextDescription> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_96130(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_f434b() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ExecutionContextDescription_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_InternalPropertyDescriptor_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<InternalPropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<InternalPropertyDescriptor> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<InternalPropertyDescriptor>::v8_crdtp_dtor_0f309,
        delete: |p0| unsafe {
            ProtocolObject::<InternalPropertyDescriptor>::v8_crdtp_dtor_0f309(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_0f309(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_12ba3() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_InternalPropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_ObjectPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<ObjectPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<ObjectPreview> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ObjectPreview>::v8_crdtp_dtor_75474,
            delete: |p0| unsafe {
                ProtocolObject::<ObjectPreview>::v8_crdtp_dtor_75474(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<ObjectPreview> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_75474(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_357e9() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_ObjectPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_PrivatePropertyDescriptor_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<PrivatePropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<PrivatePropertyDescriptor> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<PrivatePropertyDescriptor>::v8_crdtp_dtor_65312,
        delete: |p0| unsafe {
            ProtocolObject::<PrivatePropertyDescriptor>::v8_crdtp_dtor_65312(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_65312(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_30435() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_PrivatePropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_PropertyDescriptor_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<PropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<PropertyDescriptor> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<PropertyDescriptor>::v8_crdtp_dtor_a3256,
        delete: |p0| unsafe {
            ProtocolObject::<PropertyDescriptor>::v8_crdtp_dtor_a3256(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<PropertyDescriptor> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_a3256(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_02efb() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_PropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_PropertyPreview_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<PropertyPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<PropertyPreview> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<PropertyPreview>::v8_crdtp_dtor_01b66,
            delete: |p0| unsafe {
                ProtocolObject::<PropertyPreview>::v8_crdtp_dtor_01b66(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<PropertyPreview> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_01b66(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_Clone__const_99fe9(this: *const Self) -> unique_ptr_PropertyPreview {
        let mut serialized = vector_JsType::new();
        let _serialized = rt::guard(&raw mut serialized);
        PropertyPreview::AppendSerialized(this as *const PropertyPreview, &raw mut serialized);
        unique_ptr_PropertyPreview::new(StatusOr::<unique_ptr_PropertyPreview>::v8_crdtp_value_88c0d(
            &mut rt::scoped(DeserializableProtocolObject::<PropertyPreview>::v8_crdtp_ReadFrom_vector_u8_14f96(
                &mut rt::scoped(vector_JsType::__Cr_new_T_8c437(&raw mut serialized)).0,
            ))
            .0,
        ))
    }

    #[inline]
    pub unsafe fn v8_crdtp_new_69825() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_PropertyPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_RemoteObject_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<RemoteObject>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<RemoteObject> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<RemoteObject>::v8_crdtp_dtor_bc044,
            delete: |p0| unsafe {
                ProtocolObject::<RemoteObject>::v8_crdtp_dtor_bc044(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<RemoteObject> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_bc044(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_85f00() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_RemoteObject_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_SerializationOptions_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_vtable<SerializationOptions>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_vtable::<SerializationOptions> {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SerializationOptions>::v8_crdtp_dtor_6239a,
        delete: |p0| unsafe {
            ProtocolObject::<SerializationOptions>::v8_crdtp_dtor_6239a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl ProtocolObject<SerializationOptions> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_6239a(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_e177e() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_SerializationOptions_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_StackTrace_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<StackTrace>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<StackTrace> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<StackTrace>::v8_crdtp_dtor_89f6e,
            delete: |p0| unsafe {
                ProtocolObject::<StackTrace>::v8_crdtp_dtor_89f6e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<StackTrace> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_89f6e(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_b94c7() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_StackTrace_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_StackTraceId_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<StackTraceId>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<StackTraceId> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<StackTraceId>::v8_crdtp_dtor_83d96,
            delete: |p0| unsafe {
                ProtocolObject::<StackTraceId>::v8_crdtp_dtor_83d96(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<StackTraceId> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_83d96(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_7e1df() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_StackTraceId_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ProtocolObject_Domain_VTABLE: rt::Const<(rt::VTable<ProtocolObject_vtable<Domain>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_vtable::<Domain> {
            AppendSerialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Domain>::v8_crdtp_dtor_092ec,
            delete: |p0| unsafe {
                ProtocolObject::<Domain>::v8_crdtp_dtor_092ec(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl ProtocolObject<Domain> {
    #[inline]
    pub unsafe fn v8_crdtp_dtor_092ec(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn v8_crdtp_new_b1207() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const ProtocolObject_Domain_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_d1e59<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ConsoleMessage> {
    #[inline]
    pub unsafe fn Serialize_ConsoleMessage_ref(value: *const ConsoleMessage, bytes: *mut vector_JsType) {
        ConsoleMessage::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<BreakLocation> {
    #[inline]
    pub unsafe fn Serialize_BreakLocation_ref(value: *const BreakLocation, bytes: *mut vector_JsType) {
        BreakLocation::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<crate::gen_::src::inspector::protocol::Debugger::CallFrame> {
    #[inline]
    pub unsafe fn v8_crdtp_Serialize_CallFrame_ref_vector_u8_ptr_2b71f(
        value: *const crate::gen_::src::inspector::protocol::Debugger::CallFrame,
        bytes: *mut vector_JsType,
    ) {
        crate::gen_::src::inspector::protocol::Debugger::CallFrame::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<DebugSymbols> {
    #[inline]
    pub unsafe fn Serialize_DebugSymbols_ref(value: *const DebugSymbols, bytes: *mut vector_JsType) {
        DebugSymbols::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<Location> {
    #[inline]
    pub unsafe fn Serialize_Location_ref(value: *const Location, bytes: *mut vector_JsType) {
        Location::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn Serialize_ResolvedBreakpoint_ref(value: *const ResolvedBreakpoint, bytes: *mut vector_JsType) {
        ResolvedBreakpoint::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<Scope> {
    #[inline]
    pub unsafe fn Serialize(value: *const Scope, bytes: *mut vector_JsType) { Scope::AppendSerialized(value, bytes); }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ScriptPosition> {
    #[inline]
    pub unsafe fn Serialize_ScriptPosition_ref(value: *const ScriptPosition, bytes: *mut vector_JsType) {
        ScriptPosition::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<SearchMatch> {
    #[inline]
    pub unsafe fn Serialize_SearchMatch_ref(value: *const SearchMatch, bytes: *mut vector_JsType) {
        SearchMatch::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<WasmDisassemblyChunk> {
    #[inline]
    pub unsafe fn Serialize_WasmDisassemblyChunk_ref(value: *const WasmDisassemblyChunk, bytes: *mut vector_JsType) {
        WasmDisassemblyChunk::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<SamplingHeapProfile> {
    #[inline]
    pub unsafe fn Serialize_SamplingHeapProfile_ref(value: *const SamplingHeapProfile, bytes: *mut vector_JsType) {
        SamplingHeapProfile::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn Serialize_SamplingHeapProfileNode_ref(
        value: *const SamplingHeapProfileNode,
        bytes: *mut vector_JsType,
    ) {
        SamplingHeapProfileNode::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn Serialize_SamplingHeapProfileSample_ref(
        value: *const SamplingHeapProfileSample,
        bytes: *mut vector_JsType,
    ) {
        SamplingHeapProfileSample::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<CoverageRange> {
    #[inline]
    pub unsafe fn Serialize_CoverageRange_ref(value: *const CoverageRange, bytes: *mut vector_JsType) {
        CoverageRange::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<FunctionCoverage> {
    #[inline]
    pub unsafe fn Serialize_FunctionCoverage_ref(value: *const FunctionCoverage, bytes: *mut vector_JsType) {
        FunctionCoverage::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<PositionTickInfo> {
    #[inline]
    pub unsafe fn Serialize_PositionTickInfo_ref(value: *const PositionTickInfo, bytes: *mut vector_JsType) {
        PositionTickInfo::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<Profile> {
    #[inline]
    pub unsafe fn Serialize_Profile_ref(value: *const Profile, bytes: *mut vector_JsType) {
        Profile::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ProfileNode> {
    #[inline]
    pub unsafe fn Serialize_ProfileNode_ref(value: *const ProfileNode, bytes: *mut vector_JsType) {
        ProfileNode::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ScriptCoverage> {
    #[inline]
    pub unsafe fn Serialize_ScriptCoverage_ref(value: *const ScriptCoverage, bytes: *mut vector_JsType) {
        ScriptCoverage::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<CallFrame> {
    #[inline]
    pub unsafe fn v8_crdtp_Serialize_CallFrame_ref_vector_u8_ptr_5eb88(
        value: *const CallFrame,
        bytes: *mut vector_JsType,
    ) {
        CallFrame::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<CustomPreview> {
    #[inline]
    pub unsafe fn Serialize_CustomPreview_ref(value: *const CustomPreview, bytes: *mut vector_JsType) {
        CustomPreview::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<DeepSerializedValue> {
    #[inline]
    pub unsafe fn Serialize_DeepSerializedValue_ref(value: *const DeepSerializedValue, bytes: *mut vector_JsType) {
        DeepSerializedValue::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<EntryPreview> {
    #[inline]
    pub unsafe fn Serialize_EntryPreview_ref(value: *const EntryPreview, bytes: *mut vector_JsType) {
        EntryPreview::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ExceptionDetails> {
    #[inline]
    pub unsafe fn Serialize_ExceptionDetails_ref(value: *const ExceptionDetails, bytes: *mut vector_JsType) {
        ExceptionDetails::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ExecutionContextDescription> {
    #[inline]
    pub unsafe fn Serialize_ExecutionContextDescription_ref(
        value: *const ExecutionContextDescription,
        bytes: *mut vector_JsType,
    ) {
        ExecutionContextDescription::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn Serialize_InternalPropertyDescriptor_ref(
        value: *const InternalPropertyDescriptor,
        bytes: *mut vector_JsType,
    ) {
        InternalPropertyDescriptor::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<ObjectPreview> {
    #[inline]
    pub unsafe fn Serialize_ObjectPreview_ref(value: *const ObjectPreview, bytes: *mut vector_JsType) {
        ObjectPreview::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn Serialize_PrivatePropertyDescriptor_ref(
        value: *const PrivatePropertyDescriptor,
        bytes: *mut vector_JsType,
    ) {
        PrivatePropertyDescriptor::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<PropertyDescriptor> {
    #[inline]
    pub unsafe fn Serialize_PropertyDescriptor_ref(value: *const PropertyDescriptor, bytes: *mut vector_JsType) {
        PropertyDescriptor::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<PropertyPreview> {
    #[inline]
    pub unsafe fn Serialize_PropertyPreview_ref(value: *const PropertyPreview, bytes: *mut vector_JsType) {
        PropertyPreview::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<RemoteObject> {
    #[inline]
    pub unsafe fn Serialize_RemoteObject_ref(value: *const RemoteObject, bytes: *mut vector_JsType) {
        RemoteObject::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<StackTrace> {
    #[inline]
    pub unsafe fn Serialize_StackTrace_ref(value: *const StackTrace, bytes: *mut vector_JsType) {
        StackTrace::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<StackTraceId> {
    #[inline]
    pub unsafe fn Serialize_StackTraceId_ref(value: *const StackTraceId, bytes: *mut vector_JsType) {
        StackTraceId::AppendSerialized(value, bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_d1e59<Domain> {
    #[inline]
    pub unsafe fn Serialize_Domain_ref(value: *const Domain, bytes: *mut vector_JsType) {
        Domain::AppendSerialized(value, bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_crdtp_ProtocolTypeTraits_3c3e5<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_Location> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_Location_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_Location,
    ) -> bool {
        let mut res = DeserializableProtocolObject::<Location>::v8_crdtp_Deserialize_DeserializerState_ptr_ad33e(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_Location::op_assign_unique_ptr_Location_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_Location_ref(value: unique_ptr_Location, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<Location>::Serialize_Location_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_LocationRange> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_LocationRange_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_LocationRange,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<LocationRange>::v8_crdtp_Deserialize_DeserializerState_ptr_7b8f7(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_LocationRange::op_assign_unique_ptr_LocationRange_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_Scope> {
    #[inline]
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_Scope) -> bool {
        let mut res = DeserializableProtocolObject::<Scope>::v8_crdtp_Deserialize_DeserializerState_ptr_2e9b8(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_Scope::op_assign_unique_ptr_Scope_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize(value: unique_ptr_Scope, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<Scope>::Serialize(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_ScriptPosition> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_ScriptPosition_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_ScriptPosition,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<ScriptPosition>::v8_crdtp_Deserialize_DeserializerState_ptr_86dbe(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_ScriptPosition::op_assign_unique_ptr_ScriptPosition_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_SamplingHeapProfileNode_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_SamplingHeapProfileNode,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<SamplingHeapProfileNode>::v8_crdtp_Deserialize_DeserializerState_ptr_414c4(
                state,
            );
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_SamplingHeapProfileNode::op_assign_unique_ptr_SamplingHeapProfileNode_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_SamplingHeapProfileNode_ref(
        value: unique_ptr_SamplingHeapProfileNode,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<SamplingHeapProfileNode>::Serialize_SamplingHeapProfileNode_ref(
            value.op_deref(),
            bytes,
        );
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_SamplingHeapProfileSample_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_SamplingHeapProfileSample,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<SamplingHeapProfileSample>::v8_crdtp_Deserialize_DeserializerState_ptr_81719(
                state,
            );
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_SamplingHeapProfileSample::op_assign_unique_ptr_SamplingHeapProfileSample_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_SamplingHeapProfileSample_ref(
        value: unique_ptr_SamplingHeapProfileSample,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<SamplingHeapProfileSample>::Serialize_SamplingHeapProfileSample_ref(
            value.op_deref(),
            bytes,
        );
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_CoverageRange> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_CoverageRange_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_CoverageRange,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<CoverageRange>::v8_crdtp_Deserialize_DeserializerState_ptr_aa627(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_CoverageRange::op_assign_unique_ptr_CoverageRange_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_CoverageRange_ref(value: unique_ptr_CoverageRange, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<CoverageRange>::Serialize_CoverageRange_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_FunctionCoverage> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_FunctionCoverage_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_FunctionCoverage,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<FunctionCoverage>::v8_crdtp_Deserialize_DeserializerState_ptr_d6f67(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_FunctionCoverage::op_assign_unique_ptr_FunctionCoverage_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_FunctionCoverage_ref(
        value: unique_ptr_FunctionCoverage,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<FunctionCoverage>::Serialize_FunctionCoverage_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_PositionTickInfo> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_PositionTickInfo_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_PositionTickInfo,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<PositionTickInfo>::v8_crdtp_Deserialize_DeserializerState_ptr_7ca1f(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_PositionTickInfo::op_assign_unique_ptr_PositionTickInfo_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_PositionTickInfo_ref(
        value: unique_ptr_PositionTickInfo,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<PositionTickInfo>::Serialize_PositionTickInfo_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_ProfileNode> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_ProfileNode_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_ProfileNode,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<ProfileNode>::v8_crdtp_Deserialize_DeserializerState_ptr_81c07(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_ProfileNode::op_assign_unique_ptr_ProfileNode_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_ProfileNode_ref(value: unique_ptr_ProfileNode, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<ProfileNode>::Serialize_ProfileNode_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_CallArgument> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_CallArgument_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_CallArgument,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<CallArgument>::v8_crdtp_Deserialize_DeserializerState_ptr_5a4aa(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_CallArgument::op_assign_unique_ptr_CallArgument_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_CallFrame_2b440> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_CallFrame_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_CallFrame_2b440,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<CallFrame>::v8_crdtp_Deserialize_DeserializerState_ptr_fd3d2(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_CallFrame_2b440::op_assign_unique_ptr_CallFrame_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn v8_crdtp_Serialize_unique_ptr_CallFrame_ref_vector_u8_ptr_f7592(
        value: __Cr_unique_ptr_CallFrame_2b440,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<CallFrame>::v8_crdtp_Serialize_CallFrame_ref_vector_u8_ptr_5eb88(
            value.op_deref(),
            bytes,
        );
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_CustomPreview> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_CustomPreview_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_CustomPreview,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<CustomPreview>::v8_crdtp_Deserialize_DeserializerState_ptr_74891(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_CustomPreview::op_assign_unique_ptr_CustomPreview_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_DeepSerializedValue_2f7ec> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_DeepSerializedValue_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_DeepSerializedValue_2f7ec,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<DeepSerializedValue>::v8_crdtp_Deserialize_DeserializerState_ptr_1c4a6(
                state,
            );
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::op_assign_unique_ptr_DeepSerializedValue_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_EntryPreview> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_EntryPreview_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_EntryPreview,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<EntryPreview>::v8_crdtp_Deserialize_DeserializerState_ptr_75e47(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_EntryPreview::op_assign_unique_ptr_EntryPreview_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_EntryPreview_ref(value: unique_ptr_EntryPreview, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<EntryPreview>::Serialize_EntryPreview_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_ObjectPreview> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_ObjectPreview_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_ObjectPreview,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<ObjectPreview>::v8_crdtp_Deserialize_DeserializerState_ptr_b3174(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_PropertyPreview> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_PropertyPreview_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_PropertyPreview,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<PropertyPreview>::v8_crdtp_Deserialize_DeserializerState_ptr_ab1dc(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_PropertyPreview::op_assign_unique_ptr_PropertyPreview_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_PropertyPreview_ref(
        value: unique_ptr_PropertyPreview,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<PropertyPreview>::Serialize_PropertyPreview_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_RemoteObject_46b3c> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_RemoteObject_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<RemoteObject>::v8_crdtp_Deserialize_DeserializerState_ptr_006ae(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn Serialize_unique_ptr_RemoteObject_ref(
        value: __Cr_unique_ptr_RemoteObject_46b3c,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<RemoteObject>::Serialize_RemoteObject_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_SerializationOptions> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_SerializationOptions_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr_SerializationOptions,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<SerializationOptions>::v8_crdtp_Deserialize_DeserializerState_ptr_f134d(
                state,
            );
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        unique_ptr_SerializationOptions::op_assign_unique_ptr_SerializationOptions_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_StackTrace_d8333> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_StackTrace_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_StackTrace_d8333,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<StackTrace>::v8_crdtp_Deserialize_DeserializerState_ptr_334a9(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_StackTrace_d8333::op_assign_unique_ptr_StackTrace_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_StackTraceId_8b5b0> {
    #[inline]
    pub unsafe fn Deserialize_unique_ptr_StackTraceId_ptr(
        state: *mut DeserializerState,
        value: *mut __Cr_unique_ptr_StackTraceId_8b5b0,
    ) -> bool {
        let mut res =
            DeserializableProtocolObject::<StackTraceId>::v8_crdtp_Deserialize_DeserializerState_ptr_e648c(state);
        let _res = rt::guard(&raw mut res);
        if !res.to_bool() {
            return false;
        }
        __Cr_unique_ptr_StackTraceId_8b5b0::op_assign_unique_ptr_StackTraceId_ref(value, &raw mut res);
        true
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_BreakLocation> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_BreakLocation_ref(value: unique_ptr_BreakLocation, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<BreakLocation>::Serialize_BreakLocation_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_CallFrame_bd9ae> {
    #[inline]
    pub unsafe fn v8_crdtp_Serialize_unique_ptr_CallFrame_ref_vector_u8_ptr_b101d(
        value: __Cr_unique_ptr_CallFrame_bd9ae,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<crate::gen_::src::inspector::protocol::Debugger::CallFrame>::v8_crdtp_Serialize_CallFrame_ref_vector_u8_ptr_2b71f(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_DebugSymbols> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_DebugSymbols_ref(value: unique_ptr_DebugSymbols, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<DebugSymbols>::Serialize_DebugSymbols_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_ResolvedBreakpoint_ref(
        value: unique_ptr_ResolvedBreakpoint,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<ResolvedBreakpoint>::Serialize_ResolvedBreakpoint_ref(
            value.op_deref(),
            bytes,
        );
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_SearchMatch_f5056> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_SearchMatch_ref(
        value: __Cr_unique_ptr_SearchMatch_f5056,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<SearchMatch>::Serialize_SearchMatch_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_ScriptCoverage> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_ScriptCoverage_ref(value: unique_ptr_ScriptCoverage, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<ScriptCoverage>::Serialize_ScriptCoverage_ref(value.op_deref(), bytes);
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_InternalPropertyDescriptor_ref(
        value: unique_ptr_InternalPropertyDescriptor,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<InternalPropertyDescriptor>::Serialize_InternalPropertyDescriptor_ref(
            value.op_deref(),
            bytes,
        );
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<unique_ptr_PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_PrivatePropertyDescriptor_ref(
        value: unique_ptr_PrivatePropertyDescriptor,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<PrivatePropertyDescriptor>::Serialize_PrivatePropertyDescriptor_ref(
            value.op_deref(),
            bytes,
        );
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_PropertyDescriptor_dfb65> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_PropertyDescriptor_ref(
        value: __Cr_unique_ptr_PropertyDescriptor_dfb65,
        bytes: *mut vector_JsType,
    ) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<PropertyDescriptor>::Serialize_PropertyDescriptor_ref(
            value.op_deref(),
            bytes,
        );
    }
}

impl v8_crdtp_ProtocolTypeTraits_3c3e5<__Cr_unique_ptr_Domain_886c1> {
    #[inline]
    pub unsafe fn Serialize_unique_ptr_Domain_ref(value: __Cr_unique_ptr_Domain_886c1, bytes: *mut vector_JsType) {
        v8_crdtp_ProtocolTypeTraits_d1e59::<Domain>::Serialize_Domain_ref(value.op_deref(), bytes);
    }
}
