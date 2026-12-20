// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Debugger.cpp, gen/src/inspector/protocol/Debugger.h

use crate::gen_::include::inspector::Debugger;
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, ExceptionDetails, RemoteObject, StackTrace, StackTraceId,
};
use crate::lib::initializer_list::InitializerListU8;
use crate::lib::memory::{
    ConstructWithFrontendChannel, Delete, UniquePtrI32VectorDefaultDelete, UniquePtrString16Vector, allocator,
    default_delete, make_unique_frontend_channel, unique_ptr,
};
use crate::lib::optional::{OptionalBinary, OptionalString16, optional};
use crate::lib::span::span;
use crate::lib::utility::{PairU8SpanU8, pair};
use crate::lib::vector::{
    VectorBreakLocation, VectorCallFrame, VectorDebugSymbols, VectorLocation, VectorLocationRange,
    VectorResolvedBreakpoint, VectorScope, VectorScriptPosition, VectorSearchMatch_2, VectorU8Pair, vector,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{
    Binary, ProtocolTypeTraitsBinary, ProtocolTypeTraitsString16, convert_associated_data,
};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value_member_2;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, Construct, ContainerSerializer, DeferredMessage, DeserializableProtocolObject,
    DeserializerDescriptor, DeserializerDescriptorField, DeserializerDescriptor_2, DeserializerState, New,
    ObjectSerializer, ProtocolObject, ProtocolTypeTraits, ProtocolTypeTraitsBool, ProtocolTypeTraitsF64,
    ProtocolTypeTraitsI32, ProtocolTypeTraitsOptional, ProtocolTypeTraitsUniquePtr,
    ProtocolTypeTraitsUniquePtrVectorUniquePtr, ProtocolTypeTraitsVector, v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::offset_of;

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub base: ProtocolObject<Location>,
    pub m_script_id: String16,
    pub m_line_number: i32,
    pub m_column_number: optional<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationBuilder<const STATE: i32> {
    pub m_result: unique_ptr<Location, default_delete<Location>>,
}

impl LocationBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<Location, default_delete<Location>> {
        unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) -> *mut Self {
        Location::set_column_number((*this).m_result.arrow(), value);
        this
    }
}

impl LocationBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<Location, default_delete<Location>>::with_p(rt::new_at(
                rt::operator_new(size_of::<Location>()) as *mut Location,
                Location::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) -> *mut LocationBuilder<2> {
        Location::set_script_id((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> LocationBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut LocationBuilder<N> {
        this as *mut LocationBuilder<N>
    }
}

impl rt::Destroy for LocationBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocationBuilder<0>) { LocationBuilder::<0>::destroy(this) }
}

impl Location {
    #[inline]
    pub unsafe fn get_script_id(ret: *mut String16, this: *mut Self) {
        *ret = String16::new_copy(&raw const (*this).m_script_id);
    }

    #[inline]
    pub unsafe fn get_line_number(this: *mut Self) -> i32 { (*this).m_line_number }

    #[inline]
    pub unsafe fn get_column_number(this: *const Self, mut default_value: i32) -> i32 {
        optional::<i32>::value_or(&raw const (*this).m_column_number, &raw mut default_value)
    }

    #[inline]
    pub unsafe fn create() -> LocationBuilder<0> { LocationBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationVtable {
    pub append_serialized: unsafe fn(*const Location, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Location),
    pub delete: unsafe fn(*mut Location),
}

pub static LOCATION_VTABLE: rt::Const<(rt::VTable<LocationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocationVtable {
        append_serialized: Location::append_serialized,
        destroy: Location::destroy,
        delete: |p0| unsafe {
            Location::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPosition {
    pub base: ProtocolObject<ScriptPosition>,
    pub m_line_number: i32,
    pub m_column_number: i32,
}

impl ScriptPosition {
    #[inline]
    pub unsafe fn get_line_number(this: *mut Self) -> i32 { (*this).m_line_number }

    #[inline]
    pub unsafe fn get_column_number(this: *mut Self) -> i32 { (*this).m_column_number }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPositionVtable {
    pub append_serialized: unsafe fn(*const ScriptPosition, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ScriptPosition),
    pub delete: unsafe fn(*mut ScriptPosition),
}

pub static SCRIPT_POSITION_VTABLE: rt::Const<(rt::VTable<ScriptPositionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptPositionVtable {
        append_serialized: ScriptPosition::append_serialized,
        destroy: ScriptPosition::destroy,
        delete: |p0| unsafe {
            ScriptPosition::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRange {
    pub base: ProtocolObject<LocationRange>,
    pub m_script_id: String16,
    pub m_start: unique_ptr<ScriptPosition, default_delete<ScriptPosition>>,
    pub m_end: unique_ptr<ScriptPosition, default_delete<ScriptPosition>>,
}

impl LocationRange {
    #[inline]
    pub unsafe fn get_script_id(ret: *mut String16, this: *mut Self) {
        *ret = String16::new_copy(&raw const (*this).m_script_id);
    }

    #[inline]
    pub unsafe fn get_start(this: *mut Self) -> *mut ScriptPosition { (*this).m_start.get() }

    #[inline]
    pub unsafe fn get_end(this: *mut Self) -> *mut ScriptPosition { (*this).m_end.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRangeVtable {
    pub append_serialized: unsafe fn(*const LocationRange, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut LocationRange),
    pub delete: unsafe fn(*mut LocationRange),
}

pub static LOCATION_RANGE_VTABLE: rt::Const<(rt::VTable<LocationRangeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocationRangeVtable {
        append_serialized: LocationRange::append_serialized,
        destroy: LocationRange::destroy,
        delete: |p0| unsafe {
            LocationRange::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame {
    pub base: ProtocolObject<CallFrame>,
    pub m_call_frame_id: String16,
    pub m_function_name: String16,
    pub m_function_location: unique_ptr<Location, default_delete<Location>>,
    pub m_location: unique_ptr<Location, default_delete<Location>>,
    pub m_url: String16,
    pub m_scope_chain: unique_ptr<VectorScope, default_delete<VectorScope>>,
    pub m_this: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_return_value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_can_be_restarted: optional<bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameBuilder<const STATE: i32> {
    pub m_result: unique_ptr<CallFrame, default_delete<CallFrame>>,
}

impl CallFrameBuilder<126> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<CallFrame, default_delete<CallFrame>> {
        unique_ptr::<CallFrame, default_delete<CallFrame>>::new_move(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_can_be_restarted(this: *mut Self, value: bool) -> *mut Self {
        CallFrame::set_can_be_restarted((*this).m_result.arrow(), value);
        this
    }
}

impl CallFrameBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<CallFrame>()) as *mut CallFrame;
        CallFrame::construct(p);
        Self { m_result: unique_ptr::<CallFrame, default_delete<CallFrame>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CallFrame, default_delete<CallFrame>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame_id(this: *mut Self, value: *const String16) -> *mut CallFrameBuilder<2> {
        CallFrame::set_call_frame_id((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> CallFrameBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut CallFrameBuilder<N> {
        this as *mut CallFrameBuilder<N>
    }
}

impl rt::Destroy for CallFrameBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFrameBuilder<0>) { CallFrameBuilder::<0>::destroy(this) }
}

impl CallFrame {
    #[inline]
    pub unsafe fn get_location(this: *mut Self) -> *mut Location { (*this).m_location.get() }

    #[inline]
    pub unsafe fn create() -> CallFrameBuilder<0> { CallFrameBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameVtable {
    pub append_serialized: unsafe fn(*const CallFrame, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut CallFrame),
    pub delete: unsafe fn(*mut CallFrame),
}

pub static CALL_FRAME_VTABLE: rt::Const<(rt::VTable<CallFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallFrameVtable {
        append_serialized: CallFrame::append_serialized,
        destroy: CallFrame::destroy,
        delete: |p0| unsafe {
            CallFrame::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    pub base: ProtocolObject<Scope>,
    pub m_type: String16,
    pub m_object: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_name: OptionalString16,
    pub m_start_location: unique_ptr<Location, default_delete<Location>>,
    pub m_end_location: unique_ptr<Location, default_delete<Location>>,
    pub m_empty_reason: OptionalString16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder<const STATE: i32> {
    pub m_result: unique_ptr<Scope, default_delete<Scope>>,
}

impl ScopeBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<Scope, default_delete<Scope>> {
        unique_ptr::<Scope, default_delete<Scope>>::new_move(&raw mut (*this).m_result)
    }
}

impl ScopeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<Scope>()) as *mut Scope;
        Scope::construct(p);
        Self { m_result: unique_ptr::<Scope, default_delete<Scope>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Scope, default_delete<Scope>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) -> *mut ScopeBuilder<2> {
        Scope::set_type((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ScopeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ScopeBuilder<N> { this as *mut ScopeBuilder<N> }
}

impl rt::Destroy for ScopeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeBuilder<0>) { ScopeBuilder::<0>::destroy(this) }
}

impl Scope {
    #[inline]
    pub unsafe fn create() -> ScopeBuilder<0> { ScopeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeVtable {
    pub append_serialized: unsafe fn(*const Scope, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Scope),
    pub delete: unsafe fn(*mut Scope),
}

pub static SCOPE_VTABLE: rt::Const<(rt::VTable<ScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScopeVtable {
        append_serialized: Scope::append_serialized,
        destroy: Scope::destroy,
        delete: |p0| unsafe {
            Scope::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch {
    pub base_protocol_object: ProtocolObject<SearchMatch>,
    pub base_search_match: Debugger::SearchMatch,
    pub m_line_number: f64,
    pub m_line_content: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SearchMatch, default_delete<SearchMatch>>,
}

impl SearchMatchBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<SearchMatch, default_delete<SearchMatch>> {
        unique_ptr::<SearchMatch, default_delete<SearchMatch>>::new_move(&raw mut (*this).m_result)
    }
}

impl SearchMatchBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<SearchMatch, default_delete<SearchMatch>>::with_p(rt::new_at(
                rt::operator_new(size_of::<SearchMatch>()) as *mut SearchMatch,
                SearchMatch::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<SearchMatch, default_delete<SearchMatch>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: f64) -> *mut SearchMatchBuilder<2> {
        SearchMatch::set_line_number((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> SearchMatchBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut SearchMatchBuilder<N> {
        this as *mut SearchMatchBuilder<N>
    }
}

impl rt::Destroy for SearchMatchBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SearchMatchBuilder<0>) { SearchMatchBuilder::<0>::destroy(this) }
}

impl SearchMatch {
    #[inline]
    pub unsafe fn create() -> SearchMatchBuilder<0> { SearchMatchBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchVtable {
    pub append_serialized: unsafe fn(*const SearchMatch, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut SearchMatch),
    pub delete: unsafe fn(*mut SearchMatch),
}

#[cfg(not(feature = "libv8.so"))]
pub static SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<SearchMatchVtable>, rt::VTable<Debugger::SearchMatchVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: SearchMatchVtable {
                append_serialized: SearchMatch::append_serialized,
                destroy: SearchMatch::destroy,
                delete: |p0| unsafe {
                    SearchMatch::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(SearchMatch, base_search_match) as isize),
            type_info: std::ptr::null(),
            slots: Debugger::SearchMatchVtable {
                append_serialized: |p0, p1| unsafe {
                    SearchMatch::append_serialized(
                        (p0 as *const u8).sub(offset_of!(SearchMatch, base_search_match)) as *const SearchMatch,
                        p1,
                    )
                },
                destroy: |p0| unsafe {
                    SearchMatch::destroy(
                        (p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)) as *mut SearchMatch
                    )
                },
                delete: |p0| unsafe {
                    SearchMatch::destroy(
                        (p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)) as *mut SearchMatch
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)) as *mut rt::c_void
                    );
                },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation {
    pub base: ProtocolObject<BreakLocation>,
    pub m_script_id: String16,
    pub m_line_number: i32,
    pub m_column_number: optional<i32>,
    pub m_type: OptionalString16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationBuilder<const STATE: i32> {
    pub m_result: unique_ptr<BreakLocation, default_delete<BreakLocation>>,
}

impl BreakLocationBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<BreakLocation, default_delete<BreakLocation>> {
        unique_ptr::<BreakLocation, default_delete<BreakLocation>>::new_move(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) -> *mut Self {
        BreakLocation::set_column_number((*this).m_result.arrow(), value);
        this
    }
}

impl BreakLocationBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<BreakLocation>()) as *mut BreakLocation;
        BreakLocation::construct(p);
        Self { m_result: unique_ptr::<BreakLocation, default_delete<BreakLocation>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<BreakLocation, default_delete<BreakLocation>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) -> *mut BreakLocationBuilder<2> {
        BreakLocation::set_script_id((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> BreakLocationBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut BreakLocationBuilder<N> {
        this as *mut BreakLocationBuilder<N>
    }
}

impl rt::Destroy for BreakLocationBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakLocationBuilder<0>) { BreakLocationBuilder::<0>::destroy(this) }
}

impl BreakLocation {
    #[inline]
    pub unsafe fn create() -> BreakLocationBuilder<0> { BreakLocationBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationVtable {
    pub append_serialized: unsafe fn(*const BreakLocation, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut BreakLocation),
    pub delete: unsafe fn(*mut BreakLocation),
}

pub static BREAK_LOCATION_VTABLE: rt::Const<(rt::VTable<BreakLocationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BreakLocationVtable {
        append_serialized: BreakLocation::append_serialized,
        destroy: BreakLocation::destroy,
        delete: |p0| unsafe {
            BreakLocation::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk {
    pub base: ProtocolObject<WasmDisassemblyChunk>,
    pub m_lines: UniquePtrString16Vector,
    pub m_bytecode_offsets: UniquePtrI32VectorDefaultDelete,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunkBuilder<const STATE: i32> {
    pub m_result: unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
}

impl WasmDisassemblyChunkBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>> {
        unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::new_move(&raw mut (*this).m_result)
    }
}

impl WasmDisassemblyChunkBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::with_p(rt::new_at(
                rt::operator_new(size_of::<WasmDisassemblyChunk>()) as *mut WasmDisassemblyChunk,
                WasmDisassemblyChunk::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_bytecode_offsets(
        this: *mut Self,
        mut value: UniquePtrI32VectorDefaultDelete,
    ) -> *mut WasmDisassemblyChunkBuilder<4> {
        let _value = rt::guard(&raw mut value);
        WasmDisassemblyChunk::set_bytecode_offsets(
            (*this).m_result.arrow(),
            UniquePtrI32VectorDefaultDelete::new_move(&raw mut value),
        );
        Self::cast_state::<4>(this)
    }
}

impl<const STATE: i32> WasmDisassemblyChunkBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut WasmDisassemblyChunkBuilder<N> {
        this as *mut WasmDisassemblyChunkBuilder<N>
    }
}

impl rt::Destroy for WasmDisassemblyChunkBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmDisassemblyChunkBuilder<0>) { WasmDisassemblyChunkBuilder::<0>::destroy(this) }
}

impl WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn create() -> WasmDisassemblyChunkBuilder<0> { WasmDisassemblyChunkBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunkVtable {
    pub append_serialized: unsafe fn(*const WasmDisassemblyChunk, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut WasmDisassemblyChunk),
    pub delete: unsafe fn(*mut WasmDisassemblyChunk),
}

pub static WASM_DISASSEMBLY_CHUNK_VTABLE: rt::Const<(rt::VTable<WasmDisassemblyChunkVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblyChunkVtable {
            append_serialized: WasmDisassemblyChunk::append_serialized,
            destroy: WasmDisassemblyChunk::destroy,
            delete: |p0| unsafe {
                WasmDisassemblyChunk::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbols {
    pub base: ProtocolObject<DebugSymbols>,
    pub m_type: String16,
    pub m_external_url: OptionalString16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbolsBuilder<const STATE: i32> {
    pub m_result: unique_ptr<DebugSymbols, default_delete<DebugSymbols>>,
}

impl DebugSymbolsBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<DebugSymbols, default_delete<DebugSymbols>> {
        unique_ptr::<DebugSymbols, default_delete<DebugSymbols>>::new_move(&raw mut (*this).m_result)
    }
}

impl DebugSymbolsBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<DebugSymbols, default_delete<DebugSymbols>>::with_p(rt::new_at(
                rt::operator_new(size_of::<DebugSymbols>()) as *mut DebugSymbols,
                DebugSymbols::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut DebugSymbolsBuilder<2> { this as *mut DebugSymbolsBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<DebugSymbols, default_delete<DebugSymbols>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) -> *mut DebugSymbolsBuilder<2> {
        DebugSymbols::set_type((*this).m_result.arrow(), value);
        Self::cast_state(this)
    }
}

impl rt::Destroy for DebugSymbolsBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSymbolsBuilder<0>) { DebugSymbolsBuilder::<0>::destroy(this) }
}

impl DebugSymbols {
    #[inline]
    pub unsafe fn create() -> DebugSymbolsBuilder<0> { DebugSymbolsBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbolsVtable {
    pub append_serialized: unsafe fn(*const DebugSymbols, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut DebugSymbols),
    pub delete: unsafe fn(*mut DebugSymbols),
}

pub static DEBUG_SYMBOLS_VTABLE: rt::Const<(rt::VTable<DebugSymbolsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugSymbolsVtable {
        append_serialized: DebugSymbols::append_serialized,
        destroy: DebugSymbols::destroy,
        delete: |p0| unsafe {
            DebugSymbols::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint {
    pub base: ProtocolObject<ResolvedBreakpoint>,
    pub m_breakpoint_id: String16,
    pub m_location: unique_ptr<Location, default_delete<Location>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpointBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>,
}

impl ResolvedBreakpointBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>> {
        unique_ptr::<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>::new_move(&raw mut (*this).m_result)
    }
}

impl ResolvedBreakpointBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>::with_p(rt::new_at(
                rt::operator_new(size_of::<ResolvedBreakpoint>()) as *mut ResolvedBreakpoint,
                ResolvedBreakpoint::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_breakpoint_id(this: *mut Self, value: *const String16) -> *mut ResolvedBreakpointBuilder<2> {
        ResolvedBreakpoint::set_breakpoint_id((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ResolvedBreakpointBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ResolvedBreakpointBuilder<N> {
        this as *mut ResolvedBreakpointBuilder<N>
    }
}

impl rt::Destroy for ResolvedBreakpointBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResolvedBreakpointBuilder<0>) { ResolvedBreakpointBuilder::<0>::destroy(this) }
}

impl ResolvedBreakpoint {
    #[inline]
    pub unsafe fn create() -> ResolvedBreakpointBuilder<0> { ResolvedBreakpointBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpointVtable {
    pub append_serialized: unsafe fn(*const ResolvedBreakpoint, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ResolvedBreakpoint),
    pub delete: unsafe fn(*mut ResolvedBreakpoint),
}

pub static RESOLVED_BREAKPOINT_VTABLE: rt::Const<(rt::VTable<ResolvedBreakpointVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ResolvedBreakpointVtable {
            append_serialized: ResolvedBreakpoint::append_serialized,
            destroy: ResolvedBreakpoint::destroy,
            delete: |p0| unsafe {
                ResolvedBreakpoint::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Location {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LocationVtable)).delete)(this) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(LOCATION_VTABLE);
        String16::destroy(&raw mut (*this).m_script_id);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(Location as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Location {
    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_script_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) { (*this).m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) {
        (*this).m_column_number = optional::<i32>::from_v_ref(value);
    }
}

impl LocationBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) -> *mut LocationBuilder<6> {
        Location::set_line_number((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl Location {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_script_id: String16::new(),
            m_line_number: 0,
            m_column_number: optional::<i32>::new_2(),
        };
        this.base.base.vptr = rt::table!(LOCATION_VTABLE);
        this.m_line_number = 0;
        this
    }
}

rt::forward!(Location as New: new() -> Self = Self::new);

impl ScriptPosition {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ScriptPositionVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>); }
}

rt::forward!(ScriptPosition as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ScriptPosition {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_line_number: 0, m_column_number: 0 };
        this.base.base.vptr = rt::table!(SCRIPT_POSITION_VTABLE);
        this.m_line_number = 0;
        this.m_column_number = 0;
        this
    }
}

rt::forward!(ScriptPosition as New: new() -> Self = Self::new);

impl LocationRange {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LocationRangeVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(LOCATION_RANGE_VTABLE);
        unique_ptr::<ScriptPosition, default_delete<ScriptPosition>>::destroy::<(), (), ()>(&raw mut (*this).m_end);
        unique_ptr::<ScriptPosition, default_delete<ScriptPosition>>::destroy::<(), (), ()>(&raw mut (*this).m_start);
        String16::destroy(&raw mut (*this).m_script_id);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(LocationRange as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LocationRange {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_script_id: String16::new(),
            m_start: unique_ptr::<ScriptPosition, default_delete<ScriptPosition>>::new(),
            m_end: unique_ptr::<ScriptPosition, default_delete<ScriptPosition>>::new(),
        };
        this.base.base.vptr = rt::table!(LOCATION_RANGE_VTABLE);
        this
    }
}

rt::forward!(LocationRange as New: new() -> Self = Self::new);

impl CallFrame {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CallFrameVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CALL_FRAME_VTABLE);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(
            &raw mut (*this).m_return_value,
        );
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_this);
        unique_ptr::<VectorScope, default_delete<VectorScope>>::destroy_4(&raw mut (*this).m_scope_chain);
        String16::destroy(&raw mut (*this).m_url);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).m_location);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).m_function_location);
        String16::destroy(&raw mut (*this).m_function_name);
        String16::destroy(&raw mut (*this).m_call_frame_id);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(CallFrame as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame_id(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_call_frame_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_function_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_location(this: *mut Self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Location, default_delete<Location>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_function_location,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_location(this: *mut Self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Location, default_delete<Location>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_location,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) { String16::assign(&raw mut (*this).m_url, value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_scope_chain(this: *mut Self, mut value: unique_ptr<VectorScope, default_delete<VectorScope>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<VectorScope, default_delete<VectorScope>>::assign_move_vector(
            &raw mut (*this).m_scope_chain,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_this(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_this,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_return_value(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_return_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_can_be_restarted(this: *mut Self, value: bool) {
        (*this).m_can_be_restarted = optional::<bool>::from_v_ref(value);
    }
}

impl CallFrameBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, value: *const String16) -> *mut CallFrameBuilder<6> {
        CallFrame::set_function_name((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl CallFrameBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_location(
        this: *mut Self,
        mut value: unique_ptr<Location, default_delete<Location>>,
    ) -> *mut CallFrameBuilder<14> {
        let _value = rt::guard(&raw mut value);
        CallFrame::set_location(
            (*this).m_result.arrow(),
            unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut value),
        );
        Self::cast_state::<14>(this)
    }
}

impl CallFrameBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) -> *mut CallFrameBuilder<30> {
        CallFrame::set_url((*this).m_result.arrow(), value);
        Self::cast_state::<30>(this)
    }
}

impl CallFrameBuilder<30> {
    /// Defined below
    #[inline]
    pub unsafe fn set_scope_chain(
        this: *mut Self,
        mut value: unique_ptr<VectorScope, default_delete<VectorScope>>,
    ) -> *mut CallFrameBuilder<62> {
        let _value = rt::guard(&raw mut value);
        CallFrame::set_scope_chain(
            (*this).m_result.arrow(),
            unique_ptr::<VectorScope, default_delete<VectorScope>>::new_move(&raw mut value),
        );
        Self::cast_state::<62>(this)
    }
}

impl CallFrameBuilder<62> {
    /// Defined below
    #[inline]
    pub unsafe fn set_this(
        this: *mut Self,
        mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) -> *mut CallFrameBuilder<126> {
        let _value = rt::guard(&raw mut value);
        CallFrame::set_this(
            (*this).m_result.arrow(),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut value),
        );
        Self::cast_state::<126>(this)
    }
}

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = rt::table!(CALL_FRAME_VTABLE);
        (*this).m_call_frame_id = String16::new();
        (*this).m_function_name = String16::new();
        (*this).m_function_location = unique_ptr::<Location, default_delete<Location>>::new();
        (*this).m_location = unique_ptr::<Location, default_delete<Location>>::new();
        (*this).m_url = String16::new();
        (*this).m_scope_chain = unique_ptr::<VectorScope, default_delete<VectorScope>>::new();
        (*this).m_this = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_return_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_can_be_restarted = optional::<bool>::new_bool();
    }
}

impl Scope {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ScopeVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(SCOPE_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_empty_reason);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).m_end_location);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).m_start_location);
        OptionalString16::destroy(&raw mut (*this).m_name);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_object);
        String16::destroy(&raw mut (*this).m_type);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(Scope as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Scope {
    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_object(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_object,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_location(this: *mut Self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Location, default_delete<Location>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_start_location,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_end_location(this: *mut Self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Location, default_delete<Location>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_end_location,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_empty_reason(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_empty_reason, value);
    }
}

impl ScopeBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_object(
        this: *mut Self,
        mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) -> *mut ScopeBuilder<6> {
        let _value = rt::guard(&raw mut value);
        Scope::set_object(
            (*this).m_result.arrow(),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut value),
        );
        Self::cast_state::<6>(this)
    }
}

impl Scope {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = rt::table!(SCOPE_VTABLE);
        (*this).m_type = String16::new();
        (*this).m_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_name = OptionalString16::new();
        (*this).m_start_location = unique_ptr::<Location, default_delete<Location>>::new();
        (*this).m_end_location = unique_ptr::<Location, default_delete<Location>>::new();
        (*this).m_empty_reason = OptionalString16::new();
    }
}

rt::forward!(Scope as Construct: construct(this: *mut Self) = Self::construct);

impl SearchMatch {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SearchMatchVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = rt::table!(SEARCH_MATCH_VTABLE);
        (*this).base_search_match.base.vptr = rt::table!(SEARCH_MATCH_VTABLE, 1);
        String16::destroy(&raw mut (*this).m_line_content);
        Debugger::SearchMatch::destroy(&raw mut (*this).base_search_match);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(SearchMatch as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SearchMatch {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: f64) { (*this).m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_content(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_line_content, value);
    }
}

impl SearchMatchBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_content(this: *mut Self, value: *const String16) -> *mut SearchMatchBuilder<6> {
        SearchMatch::set_line_content((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl SearchMatch {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_protocol_object: ProtocolObject::<Self>::new(),
            base_search_match: Debugger::SearchMatch::new(),
            m_line_number: 0.0,
            m_line_content: String16::new(),
        };
        this.base_protocol_object.base.vptr = rt::table!(SEARCH_MATCH_VTABLE);
        this.base_search_match.base.vptr = rt::table!(SEARCH_MATCH_VTABLE, 1);
        this.m_line_number = 0.0;
        this
    }
}

rt::forward!(SearchMatch as New: new() -> Self = Self::new);

impl BreakLocation {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BreakLocationVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(BREAK_LOCATION_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_type);
        String16::destroy(&raw mut (*this).m_script_id);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(BreakLocation as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BreakLocation {
    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_script_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) { (*this).m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) {
        (*this).m_column_number = optional::<i32>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_type, value);
    }
}

impl BreakLocationBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) -> *mut BreakLocationBuilder<6> {
        BreakLocation::set_line_number((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl BreakLocation {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = rt::table!(BREAK_LOCATION_VTABLE);
        (*this).m_script_id = String16::new();
        (*this).m_column_number = optional::<i32>::new_2();
        (*this).m_type = OptionalString16::new();
        (*this).m_line_number = 0;
    }
}

impl WasmDisassemblyChunk {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const WasmDisassemblyChunkVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WASM_DISASSEMBLY_CHUNK_VTABLE);
        UniquePtrI32VectorDefaultDelete::destroy_2::<()>(&raw mut (*this).m_bytecode_offsets);
        UniquePtrString16Vector::destroy_4(&raw mut (*this).m_lines);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(WasmDisassemblyChunk as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl WasmDisassemblyChunk {
    /// Defined below
    #[inline]
    pub unsafe fn set_lines(this: *mut Self, mut value: UniquePtrString16Vector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrString16Vector::assign_move_vector(&raw mut (*this).m_lines, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_bytecode_offsets(this: *mut Self, mut value: UniquePtrI32VectorDefaultDelete) {
        let _value = rt::guard(&raw mut value);
        UniquePtrI32VectorDefaultDelete::assign_move_unique_ptr(&raw mut (*this).m_bytecode_offsets, &raw mut value);
    }
}

impl WasmDisassemblyChunkBuilder<4> {
    /// Defined below
    #[inline]
    pub unsafe fn set_lines(
        this: *mut Self,
        mut value: UniquePtrString16Vector,
    ) -> *mut WasmDisassemblyChunkBuilder<6> {
        let _value = rt::guard(&raw mut value);
        WasmDisassemblyChunk::set_lines((*this).m_result.arrow(), UniquePtrString16Vector::new_move(&raw mut value));
        Self::cast_state::<6>(this)
    }
}

impl WasmDisassemblyChunk {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_lines: UniquePtrString16Vector::new(),
            m_bytecode_offsets: UniquePtrI32VectorDefaultDelete::new(),
        };
        this.base.base.vptr = rt::table!(WASM_DISASSEMBLY_CHUNK_VTABLE);
        this
    }
}

impl DebugSymbols {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DebugSymbolsVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(DEBUG_SYMBOLS_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_external_url);
        String16::destroy(&raw mut (*this).m_type);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(DebugSymbols as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DebugSymbols {
    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_external_url(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_external_url, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_type: String16::new(),
            m_external_url: OptionalString16::new(),
        };
        this.base.base.vptr = rt::table!(DEBUG_SYMBOLS_VTABLE);
        this
    }
}

impl ResolvedBreakpoint {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ResolvedBreakpointVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(RESOLVED_BREAKPOINT_VTABLE);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).m_location);
        String16::destroy(&raw mut (*this).m_breakpoint_id);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(ResolvedBreakpoint as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ResolvedBreakpoint {
    /// Defined below
    #[inline]
    pub unsafe fn set_breakpoint_id(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_breakpoint_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_location(this: *mut Self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Location, default_delete<Location>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_location,
            &raw mut value,
        );
    }
}

impl ResolvedBreakpointBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_location(
        this: *mut Self,
        mut value: unique_ptr<Location, default_delete<Location>>,
    ) -> *mut ResolvedBreakpointBuilder<6> {
        let _value = rt::guard(&raw mut value);
        ResolvedBreakpoint::set_location(
            (*this).m_result.arrow(),
            unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut value),
        );
        Self::cast_state::<6>(this)
    }
}

impl ResolvedBreakpoint {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_breakpoint_id: String16::new(),
            m_location: unique_ptr::<Location, default_delete<Location>>::new(),
        };
        this.base.base.vptr = rt::table!(RESOLVED_BREAKPOINT_VTABLE);
        this
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: *const rt::Table,
}

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(BACKEND_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendVtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub continue_to_location: unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut OptionalString16),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend, optional<f64>, *mut String16),
    pub evaluate_on_call_frame: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        *mut OptionalString16,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional<f64>,
        usize,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub get_possible_breakpoints: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        usize,
        usize,
        u16,
        *mut unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>,
    ),
    pub get_script_source:
        unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut String16, *mut OptionalBinary),
    pub disassemble_wasm_module: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut OptionalString16,
        *mut i32,
        *mut UniquePtrI32VectorDefaultDelete,
        *mut unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
    ),
    pub next_wasm_disassembly_chunk: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
    ),
    pub get_wasm_bytecode: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut Binary),
    pub get_stack_trace:
        unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut unique_ptr<StackTrace, default_delete<StackTrace>>),
    pub pause: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub pause_on_async_call: unsafe fn(*mut DispatchResponse, *mut Backend, usize),
    pub remove_breakpoint: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub restart_frame: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut OptionalString16,
        *mut unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
        *mut unique_ptr<StackTrace, default_delete<StackTrace>>,
        *mut unique_ptr<StackTraceId, default_delete<StackTraceId>>,
    ),
    pub resume: unsafe fn(*mut DispatchResponse, *mut Backend, u16),
    pub search_in_content: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>,
    ),
    pub set_async_call_stack_depth: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub set_blackbox_execution_contexts: unsafe fn(*mut DispatchResponse, *mut Backend, usize),
    pub set_blackbox_patterns: unsafe fn(*mut DispatchResponse, *mut Backend, usize, u16),
    pub set_blackboxed_ranges: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, usize),
    pub set_breakpoint: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        usize,
        *mut OptionalString16,
        *mut String16,
        *mut unique_ptr<Location, default_delete<Location>>,
    ),
    pub set_instrumentation_breakpoint: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut String16),
    pub set_breakpoint_by_url: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        i32,
        *mut OptionalString16,
        *mut OptionalString16,
        *mut OptionalString16,
        usize,
        *mut OptionalString16,
        *const String16,
        *mut String16,
        *mut unique_ptr<VectorLocation, default_delete<VectorLocation>>,
    ),
    pub set_breakpoint_on_function_call:
        unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut OptionalString16, *mut String16),
    pub set_breakpoints_active: unsafe fn(*mut DispatchResponse, *mut Backend, bool),
    pub set_pause_on_exceptions: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub set_return_value: unsafe fn(*mut DispatchResponse, *mut Backend, usize),
    pub set_script_source: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
        *mut optional<bool>,
        *mut unique_ptr<StackTrace, default_delete<StackTrace>>,
        *mut unique_ptr<StackTraceId, default_delete<StackTraceId>>,
        *mut String16,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub set_skip_all_pauses: unsafe fn(*mut DispatchResponse, *mut Backend, bool),
    pub set_variable_value:
        unsafe fn(*mut DispatchResponse, *mut Backend, i32, *const String16, usize, *const String16),
    pub step_into: unsafe fn(*mut DispatchResponse, *mut Backend, u16, usize),
    pub step_out: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub step_over: unsafe fn(*mut DispatchResponse, *mut Backend, usize, usize),
}

pub static BACKEND_VTABLE: rt::Const<(rt::VTable<BackendVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackendVtable {
        destroy: Backend::destroy,
        delete: |p0| unsafe {
            Backend::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        continue_to_location: |p0, p1, p2, p3| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1, p2, p3| rt::pure_virtual(),
        evaluate_on_call_frame: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| rt::pure_virtual(),
        get_possible_breakpoints: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        get_script_source: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        disassemble_wasm_module: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        next_wasm_disassembly_chunk: |p0, p1, p2, p3| rt::pure_virtual(),
        get_wasm_bytecode: |p0, p1, p2, p3| rt::pure_virtual(),
        get_stack_trace: |p0, p1, p2, p3| rt::pure_virtual(),
        pause: |p0, p1| rt::pure_virtual(),
        pause_on_async_call: |p0, p1, p2| rt::pure_virtual(),
        remove_breakpoint: |p0, p1, p2| rt::pure_virtual(),
        restart_frame: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        resume: |p0, p1, p2| rt::pure_virtual(),
        search_in_content: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        set_async_call_stack_depth: |p0, p1, p2| rt::pure_virtual(),
        set_blackbox_execution_contexts: |p0, p1, p2| rt::pure_virtual(),
        set_blackbox_patterns: |p0, p1, p2, p3| rt::pure_virtual(),
        set_blackboxed_ranges: |p0, p1, p2, p3| rt::pure_virtual(),
        set_breakpoint: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        set_instrumentation_breakpoint: |p0, p1, p2, p3| rt::pure_virtual(),
        set_breakpoint_by_url: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| rt::pure_virtual(),
        set_breakpoint_on_function_call: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        set_breakpoints_active: |p0, p1, p2| rt::pure_virtual(),
        set_pause_on_exceptions: |p0, p1, p2| rt::pure_virtual(),
        set_return_value: |p0, p1, p2| rt::pure_virtual(),
        set_script_source: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11| rt::pure_virtual(),
        set_skip_all_pauses: |p0, p1, p2| rt::pure_virtual(),
        set_variable_value: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        step_into: |p0, p1, p2, p3| rt::pure_virtual(),
        step_out: |p0, p1| rt::pure_virtual(),
        step_over: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

// ------------- Frontend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel: *mut FrontendChannel,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: *mut FrontendChannel) -> Self { Self { frontend_channel } }
}

// ------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatcher {
    pub _empty: u8,
}

// ------------- Enum values from types.

pub static DOMAIN_NAME: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Debugger"));

pub static COMMAND_PREFIX: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"Debugger."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

impl Location {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                S_DESC.start(),
                DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

rt::forward!(Location as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"columnNumber".as_ptr(), __size: 12, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(LocationDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"lineNumber".as_ptr(), __size: 10, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(LocationDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(LocationDeserializerDescriptorClosure_2::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl LocationDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut Location)).m_column_number,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl LocationDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut Location)).m_line_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl LocationDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut Location)).m_script_id)
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Location {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_script_id,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_line_number,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<13>(rt::literal(b"columnNumber\0")),
            &raw const (*this).m_column_number,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(Location as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl ScriptPosition {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SCRIPT_POSITION_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SCRIPT_POSITION_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ScriptPosition as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SCRIPT_POSITION_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"columnNumber".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ScriptPositionDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"lineNumber".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ScriptPositionDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPositionDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ScriptPositionDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut ScriptPosition)).m_column_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPositionDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ScriptPositionDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut ScriptPosition)).m_line_number)
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ScriptPosition {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_line_number,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<13>(rt::literal(b"columnNumber\0")),
            &raw const (*this).m_column_number,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(ScriptPosition as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl LocationRange {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(LocationRange as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"end".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(LocationRangeDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(LocationRangeDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"start".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(LocationRangeDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRangeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl LocationRangeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut LocationRange)).m_end,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRangeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl LocationRangeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut LocationRange)).m_script_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRangeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl LocationRangeDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut LocationRange)).m_start,
        )
    }
}

pub static LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl LocationRange {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_script_id,
        );
        ContainerSerializer::add_field_unique_ptr::<ScriptPosition, ProtocolTypeTraits<ScriptPosition>>(
            serializer,
            make_span::<6>(rt::literal(b"start\0")),
            (*this).m_start,
        );
        ContainerSerializer::add_field_unique_ptr::<ScriptPosition, ProtocolTypeTraits<ScriptPosition>>(
            serializer,
            make_span::<4>(rt::literal(b"end\0")),
            (*this).m_end,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl CallFrame {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 9]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"callFrameId".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"canBeRestarted".as_ptr(), __size: 14, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_4::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"functionLocation".as_ptr(), __size: 16, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_5::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"functionName".as_ptr(), __size: 12, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"location".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_6::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"returnValue".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_7::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"scopeChain".as_ptr(), __size: 10, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_8::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"this".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_9::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"url".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_3::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_call_frame_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFrame)).m_can_be_restarted,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFrame)).m_function_location,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_function_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFrame)).m_location,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut CallFrame)).m_return_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorScope, default_delete<VectorScope>>>::deserialize_unique_ptr_vector_unique_ptr_ptr(__state, &raw mut (*(__obj as *mut CallFrame)).m_scope_chain)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut CallFrame)).m_this,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_url)
    }
}

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CallFrame {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"callFrameId\0")),
            &raw const (*this).m_call_frame_id,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"functionName\0")),
            &raw const (*this).m_function_name,
        );
        ContainerSerializer::add_field_unique_ptr::<Location, ProtocolTypeTraits<Location>>(
            serializer,
            make_span::<17>(rt::literal(b"functionLocation\0")),
            (*this).m_function_location,
        );
        ContainerSerializer::add_field_unique_ptr::<Location, ProtocolTypeTraits<Location>>(
            serializer,
            make_span::<9>(rt::literal(b"location\0")),
            (*this).m_location,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<4>(rt::literal(b"url\0")),
            &raw const (*this).m_url,
        );
        ContainerSerializer::add_field_unique_ptr::<VectorScope, ProtocolTypeTraitsVector<VectorScope>>(
            serializer,
            make_span::<11>(rt::literal(b"scopeChain\0")),
            (*this).m_scope_chain,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<5>(rt::literal(b"this\0")),
            (*this).m_this,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<12>(rt::literal(b"returnValue\0")),
            (*this).m_return_value,
        );
        ContainerSerializer::add_field_optional_2::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<15>(rt::literal(b"canBeRestarted\0")),
            &raw const (*this).m_can_be_restarted,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(CallFrame as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

pub static TYPE_ENUM_GLOBAL: rt::Global<*const i8> = rt::Global::new(c"global".as_ptr());

pub static TYPE_ENUM_LOCAL: rt::Global<*const i8> = rt::Global::new(c"local".as_ptr());

pub static TYPE_ENUM_WITH: rt::Global<*const i8> = rt::Global::new(c"with".as_ptr());

pub static TYPE_ENUM_CLOSURE: rt::Global<*const i8> = rt::Global::new(c"closure".as_ptr());

pub static TYPE_ENUM_CATCH: rt::Global<*const i8> = rt::Global::new(c"catch".as_ptr());

pub static TYPE_ENUM_BLOCK: rt::Global<*const i8> = rt::Global::new(c"block".as_ptr());

pub static TYPE_ENUM_SCRIPT: rt::Global<*const i8> = rt::Global::new(c"script".as_ptr());

pub static TYPE_ENUM_EVAL: rt::Global<*const i8> = rt::Global::new(c"eval".as_ptr());

pub static TYPE_ENUM_MODULE: rt::Global<*const i8> = rt::Global::new(c"module".as_ptr());

pub static WASM_EXPRESSION_STACK: rt::Global<*const i8> = rt::Global::new(c"wasm-expression-stack".as_ptr());

pub static NO_VARIABLES: rt::Global<*const i8> = rt::Global::new(c"no-variables".as_ptr());

pub static ALL_UNAVAILABLE: rt::Global<*const i8> = rt::Global::new(c"all-unavailable".as_ptr());

impl Scope {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SCOPE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SCOPE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(Scope as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SCOPE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"emptyReason".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"endLocation".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure_4::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"object".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ScopeDeserializerDescriptorClosure_5::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"startLocation".as_ptr(), __size: 13, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure_6::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"type".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ScopeDeserializerDescriptorClosure::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut Scope)).m_empty_reason,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut Scope)).m_end_location,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut Scope)).m_object,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut Scope)).m_start_location,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_type)
    }
}

pub static SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Scope {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"type\0"), &raw const (*this).m_type, serializer);
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<7>(rt::literal(b"object\0")),
            (*this).m_object,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<5>(rt::literal(b"name\0")),
            &raw const (*this).m_name,
        );
        ContainerSerializer::add_field_unique_ptr::<Location, ProtocolTypeTraits<Location>>(
            serializer,
            make_span::<14>(rt::literal(b"startLocation\0")),
            (*this).m_start_location,
        );
        ContainerSerializer::add_field_unique_ptr::<Location, ProtocolTypeTraits<Location>>(
            serializer,
            make_span::<12>(rt::literal(b"endLocation\0")),
            (*this).m_end_location,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"emptyReason\0")),
            &raw const (*this).m_empty_reason,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(Scope as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl SearchMatch {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SearchMatch as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"lineContent".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SearchMatchDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"lineNumber".as_ptr(), __size: 10, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SearchMatchDeserializerDescriptorClosure_2::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SearchMatchDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut SearchMatch)).m_line_content)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SearchMatchDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, &raw mut (*(__obj as *mut SearchMatch)).m_line_number)
    }
}

pub static SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SearchMatch {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_line_number,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"lineContent\0")),
            &raw const (*this).m_line_content,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(SearchMatch as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl Debugger::SearchMatch {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_search_match(
            &mut rt::scoped(DeserializableProtocolObject::<SearchMatch>::from_binary(data, length)).0,
        )
    }
}

pub static DEBUGGER_STATEMENT: rt::Global<*const i8> = rt::Global::new(c"debuggerStatement".as_ptr());

pub static TYPE_ENUM_CALL: rt::Global<*const i8> = rt::Global::new(c"call".as_ptr());

pub static TYPE_ENUM_RETURN: rt::Global<*const i8> = rt::Global::new(c"return".as_ptr());

impl BreakLocation {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"columnNumber".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"lineNumber".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"type".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure_4::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut BreakLocation)).m_column_number,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut BreakLocation)).m_line_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut BreakLocation)).m_script_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut BreakLocation)).m_type,
        )
    }
}

pub static BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BreakLocation {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_script_id,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_line_number,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<13>(rt::literal(b"columnNumber\0")),
            &raw const (*this).m_column_number,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<5>(rt::literal(b"type\0")),
            &raw const (*this).m_type,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(BreakLocation as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl WasmDisassemblyChunk {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"bytecodeOffsets".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(WasmDisassemblyChunkDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"lines".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(WasmDisassemblyChunkDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunkDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl WasmDisassemblyChunkDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrI32VectorDefaultDelete>::deserialize_void(
            __state,
            &raw mut (*(__obj as *mut WasmDisassemblyChunk)).m_bytecode_offsets,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunkDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl WasmDisassemblyChunkDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrString16Vector>::deserialize(
            __state,
            &raw mut (*(__obj as *mut WasmDisassemblyChunk)).m_lines,
        )
    }
}

pub static WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmDisassemblyChunk {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_unique_ptr::<
            vector<String16, allocator<String16>>,
            ProtocolTypeTraitsVector<vector<String16, allocator<String16>>>,
        >(serializer, make_span::<6>(rt::literal(b"lines\0")), (*this).m_lines);
        ContainerSerializer::add_field_unique_ptr::<
            vector<i32, allocator<i32>>,
            ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>,
        >(serializer, make_span::<16>(rt::literal(b"bytecodeOffsets\0")), (*this).m_bytecode_offsets);
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(WasmDisassemblyChunk as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

pub static JAVA_SCRIPT: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"JavaScript"));

pub static WEB_ASSEMBLY: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"WebAssembly"));

pub static SOURCE_MAP: rt::Global<*const i8> = rt::Global::new(c"SourceMap".as_ptr());

pub static EMBEDDED_DWARF: rt::Global<*const i8> = rt::Global::new(c"EmbeddedDWARF".as_ptr());

pub static EXTERNAL_DWARF: rt::Global<*const i8> = rt::Global::new(c"ExternalDWARF".as_ptr());

impl DebugSymbols {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"externalURL".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(DebugSymbolsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"type".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(DebugSymbolsDeserializerDescriptorClosure::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbolsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl DebugSymbolsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut DebugSymbols)).m_external_url,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbolsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DebugSymbolsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut DebugSymbols)).m_type)
    }
}

pub static DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DebugSymbols {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"type\0"), &raw const (*this).m_type, serializer);
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"externalURL\0")),
            &raw const (*this).m_external_url,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(DebugSymbols as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl ResolvedBreakpoint {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"breakpointId".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ResolvedBreakpointDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"location".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ResolvedBreakpointDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpointDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ResolvedBreakpointDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ResolvedBreakpoint)).m_breakpoint_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpointDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ResolvedBreakpointDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ResolvedBreakpoint)).m_location,
        )
    }
}

pub static RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ResolvedBreakpoint {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"breakpointId\0")),
            &raw const (*this).m_breakpoint_id,
        );
        ContainerSerializer::add_field_unique_ptr::<Location, ProtocolTypeTraits<Location>>(
            serializer,
            make_span::<9>(rt::literal(b"location\0")),
            (*this).m_location,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(ResolvedBreakpoint as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

// ------------- Enum values from params.

pub static ANY: rt::Global<*const i8> = rt::Global::new(c"any".as_ptr());

pub static CURRENT: rt::Global<*const i8> = rt::Global::new(c"current".as_ptr());

pub static STEP_INTO: rt::Global<*const i8> = rt::Global::new(c"StepInto".as_ptr());

pub static BEFORE_SCRIPT_EXECUTION: rt::Global<*const i8> = rt::Global::new(c"beforeScriptExecution".as_ptr());

pub static BEFORE_SCRIPT_WITH_SOURCE_MAP_EXECUTION: rt::Global<*const i8> =
    rt::Global::new(c"beforeScriptWithSourceMapExecution".as_ptr());

pub static NONE: rt::Global<*const i8> = rt::Global::new(c"none".as_ptr());

pub static CAUGHT: rt::Global<*const i8> = rt::Global::new(c"caught".as_ptr());

pub static UNCAUGHT: rt::Global<*const i8> = rt::Global::new(c"uncaught".as_ptr());

pub static ALL: rt::Global<*const i8> = rt::Global::new(c"all".as_ptr());

pub static OK: rt::Global<*const i8> = rt::Global::new(c"Ok".as_ptr());

pub static COMPILE_ERROR: rt::Global<*const i8> = rt::Global::new(c"CompileError".as_ptr());

pub static BLOCKED_BY_ACTIVE_GENERATOR: rt::Global<*const i8> = rt::Global::new(c"BlockedByActiveGenerator".as_ptr());

pub static BLOCKED_BY_ACTIVE_FUNCTION: rt::Global<*const i8> = rt::Global::new(c"BlockedByActiveFunction".as_ptr());

pub static BLOCKED_BY_TOP_LEVEL_ES_MODULE_CHANGE: rt::Global<*const i8> =
    rt::Global::new(c"BlockedByTopLevelEsModuleChange".as_ptr());

pub static AMBIGUOUS: rt::Global<*const i8> = rt::Global::new(c"ambiguous".as_ptr());

pub static ASSERT: rt::Global<*const i8> = rt::Global::new(c"assert".as_ptr());

pub static CSP_VIOLATION: rt::Global<*const i8> = rt::Global::new(c"CSPViolation".as_ptr());

pub static DEBUG_COMMAND: rt::Global<*const i8> = rt::Global::new(c"debugCommand".as_ptr());

pub static DOM: rt::Global<*const i8> = rt::Global::new(c"DOM".as_ptr());

pub static EVENT_LISTENER: rt::Global<*const i8> = rt::Global::new(c"EventListener".as_ptr());

pub static EXCEPTION: rt::Global<*const i8> = rt::Global::new(c"exception".as_ptr());

pub static INSTRUMENTATION: rt::Global<*const i8> = rt::Global::new(c"instrumentation".as_ptr());

pub static OOM: rt::Global<*const i8> = rt::Global::new(c"OOM".as_ptr());

pub static OTHER: rt::Global<*const i8> = rt::Global::new(c"other".as_ptr());

pub static PROMISE_REJECTION: rt::Global<*const i8> = rt::Global::new(c"promiseRejection".as_ptr());

pub static XHR: rt::Global<*const i8> = rt::Global::new(c"XHR".as_ptr());

pub static STEP: rt::Global<*const i8> = rt::Global::new(c"step".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static AMBIGUOUS_2: rt::Global<*const i8> = rt::Global::new(c"ambiguous".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static ASSERT_2: rt::Global<*const i8> = rt::Global::new(c"assert".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static CSP_VIOLATION_2: rt::Global<*const i8> = rt::Global::new(c"CSPViolation".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static DEBUG_COMMAND_2: rt::Global<*const i8> = rt::Global::new(c"debugCommand".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static DOM_2: rt::Global<*const i8> = rt::Global::new(c"DOM".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static EVENT_LISTENER_2: rt::Global<*const i8> = rt::Global::new(c"EventListener".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static EXCEPTION_2: rt::Global<*const i8> = rt::Global::new(c"exception".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static INSTRUMENTATION_2: rt::Global<*const i8> = rt::Global::new(c"instrumentation".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static OOM_2: rt::Global<*const i8> = rt::Global::new(c"OOM".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static OTHER_2: rt::Global<*const i8> = rt::Global::new(c"other".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static PROMISE_REJECTION_2: rt::Global<*const i8> = rt::Global::new(c"promiseRejection".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static XHR_2: rt::Global<*const i8> = rt::Global::new(c"XHR".as_ptr());

#[cfg(not(feature = "libv8.so"))]
pub static STEP_2: rt::Global<*const i8> = rt::Global::new(c"step".as_ptr());

impl Frontend {
    // ------------- Frontend notifications.

    pub unsafe fn breakpoint_resolved(
        this: *mut Self,
        breakpoint_id: *const String16,
        mut location: unique_ptr<Location, default_delete<Location>>,
    ) {
        let _location = rt::guard(&raw mut location);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"breakpointId\0")),
            breakpoint_id,
        );
        ObjectSerializer::add_field::<
            unique_ptr<Location, default_delete<Location>>,
            Location,
            ProtocolTypeTraits<Location>,
        >(serializer, make_span::<9>(rt::literal(b"location\0")), location);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Debugger.breakpointResolved".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn paused(
        this: *mut Self,
        mut call_frames: unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
        reason: *const String16,
        mut data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        mut hit_breakpoints: UniquePtrString16Vector,
        mut async_stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        mut async_stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
        mut async_call_stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
    ) {
        let _call_frames = rt::guard(&raw mut call_frames);
        let _data = rt::guard(&raw mut data);
        let _hit_breakpoints = rt::guard(&raw mut hit_breakpoints);
        let _async_stack_trace = rt::guard(&raw mut async_stack_trace);
        let _async_stack_trace_id = rt::guard(&raw mut async_stack_trace_id);
        let _async_call_stack_trace_id = rt::guard(&raw mut async_call_stack_trace_id);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
            VectorCallFrame,
            ProtocolTypeTraitsVector<VectorCallFrame>,
        >(serializer, make_span::<11>(rt::literal(b"callFrames\0")), call_frames);
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<7>(rt::literal(b"reason\0")),
            reason,
        );
        ObjectSerializer::add_field_dictionary_value(serializer, make_span::<5>(rt::literal(b"data\0")), data);
        ObjectSerializer::add_field::<
            UniquePtrString16Vector,
            vector<String16, allocator<String16>>,
            ProtocolTypeTraitsVector<vector<String16, allocator<String16>>>,
        >(serializer, make_span::<15>(rt::literal(b"hitBreakpoints\0")), hit_breakpoints);
        ObjectSerializer::add_field::<
            unique_ptr<StackTrace, default_delete<StackTrace>>,
            StackTrace,
            ProtocolTypeTraits<StackTrace>,
        >(serializer, make_span::<16>(rt::literal(b"asyncStackTrace\0")), async_stack_trace);
        ObjectSerializer::add_field::<
            unique_ptr<StackTraceId, default_delete<StackTraceId>>,
            StackTraceId,
            ProtocolTypeTraits<StackTraceId>,
        >(serializer, make_span::<18>(rt::literal(b"asyncStackTraceId\0")), async_stack_trace_id);
        ObjectSerializer::add_field::<
            unique_ptr<StackTraceId, default_delete<StackTraceId>>,
            StackTraceId,
            ProtocolTypeTraits<StackTraceId>,
        >(serializer, make_span::<22>(rt::literal(b"asyncCallStackTraceId\0")), async_call_stack_trace_id);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Debugger.paused".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn resumed(this: *mut Self) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(
                c"Debugger.resumed".as_ptr(),
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            ),
        );
    }

    pub unsafe fn script_failed_to_parse(
        this: *mut Self,
        script_id: *const String16,
        url: *const String16,
        start_line: i32,
        start_column: i32,
        end_line: i32,
        end_column: i32,
        execution_context_id: i32,
        hash: *const String16,
        build_id: *const String16,
        mut execution_context_aux_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        source_map_url: *mut OptionalString16,
        has_source_url: optional<bool>,
        is_module: optional<bool>,
        length: optional<i32>,
        mut stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        code_offset: optional<i32>,
        script_language: *mut OptionalString16,
        embedder_name: *mut OptionalString16,
    ) {
        let _execution_context_aux_data = rt::guard(&raw mut execution_context_aux_data);
        let _stack_trace = rt::guard(&raw mut stack_trace);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            script_id,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<4>(rt::literal(b"url\0")),
            url,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<10>(rt::literal(b"startLine\0")),
            &raw const start_line,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<12>(rt::literal(b"startColumn\0")),
            &raw const start_column,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<8>(rt::literal(b"endLine\0")),
            &raw const end_line,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<10>(rt::literal(b"endColumn\0")),
            &raw const end_column,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const execution_context_id,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<5>(rt::literal(b"hash\0")),
            hash,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"buildId\0")),
            build_id,
        );
        ObjectSerializer::add_field_dictionary_value(
            serializer,
            make_span::<24>(rt::literal(b"executionContextAuxData\0")),
            execution_context_aux_data,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"sourceMapURL\0")),
            source_map_url,
        );
        ObjectSerializer::add_field_optional::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<13>(rt::literal(b"hasSourceURL\0")),
            &raw const has_source_url,
        );
        ObjectSerializer::add_field_optional::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<9>(rt::literal(b"isModule\0")),
            &raw const is_module,
        );
        ObjectSerializer::add_field_optional::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<7>(rt::literal(b"length\0")),
            &raw const length,
        );
        ObjectSerializer::add_field::<
            unique_ptr<StackTrace, default_delete<StackTrace>>,
            StackTrace,
            ProtocolTypeTraits<StackTrace>,
        >(serializer, make_span::<11>(rt::literal(b"stackTrace\0")), stack_trace);
        ObjectSerializer::add_field_optional::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<11>(rt::literal(b"codeOffset\0")),
            &raw const code_offset,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<15>(rt::literal(b"scriptLanguage\0")),
            script_language,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"embedderName\0")),
            embedder_name,
        );
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Debugger.scriptFailedToParse".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn script_parsed(
        this: *mut Self,
        script_id: *const String16,
        url: *const String16,
        start_line: i32,
        start_column: i32,
        end_line: i32,
        end_column: i32,
        execution_context_id: i32,
        hash: *const String16,
        build_id: *const String16,
        mut execution_context_aux_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        is_live_edit: optional<bool>,
        source_map_url: *mut OptionalString16,
        has_source_url: optional<bool>,
        is_module: optional<bool>,
        length: optional<i32>,
        mut stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        code_offset: optional<i32>,
        script_language: *mut OptionalString16,
        mut debug_symbols: unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>,
        embedder_name: *mut OptionalString16,
        mut resolved_breakpoints: unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>,
    ) {
        let _execution_context_aux_data = rt::guard(&raw mut execution_context_aux_data);
        let _stack_trace = rt::guard(&raw mut stack_trace);
        let _debug_symbols = rt::guard(&raw mut debug_symbols);
        let _resolved_breakpoints = rt::guard(&raw mut resolved_breakpoints);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            script_id,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<4>(rt::literal(b"url\0")),
            url,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<10>(rt::literal(b"startLine\0")),
            &raw const start_line,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<12>(rt::literal(b"startColumn\0")),
            &raw const start_column,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<8>(rt::literal(b"endLine\0")),
            &raw const end_line,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<10>(rt::literal(b"endColumn\0")),
            &raw const end_column,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const execution_context_id,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<5>(rt::literal(b"hash\0")),
            hash,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"buildId\0")),
            build_id,
        );
        ObjectSerializer::add_field_dictionary_value(
            serializer,
            make_span::<24>(rt::literal(b"executionContextAuxData\0")),
            execution_context_aux_data,
        );
        ObjectSerializer::add_field_optional::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<11>(rt::literal(b"isLiveEdit\0")),
            &raw const is_live_edit,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"sourceMapURL\0")),
            source_map_url,
        );
        ObjectSerializer::add_field_optional::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<13>(rt::literal(b"hasSourceURL\0")),
            &raw const has_source_url,
        );
        ObjectSerializer::add_field_optional::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<9>(rt::literal(b"isModule\0")),
            &raw const is_module,
        );
        ObjectSerializer::add_field_optional::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<7>(rt::literal(b"length\0")),
            &raw const length,
        );
        ObjectSerializer::add_field::<
            unique_ptr<StackTrace, default_delete<StackTrace>>,
            StackTrace,
            ProtocolTypeTraits<StackTrace>,
        >(serializer, make_span::<11>(rt::literal(b"stackTrace\0")), stack_trace);
        ObjectSerializer::add_field_optional::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<11>(rt::literal(b"codeOffset\0")),
            &raw const code_offset,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<15>(rt::literal(b"scriptLanguage\0")),
            script_language,
        );
        ObjectSerializer::add_field::<
            unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>,
            VectorDebugSymbols,
            ProtocolTypeTraitsVector<VectorDebugSymbols>,
        >(serializer, make_span::<13>(rt::literal(b"debugSymbols\0")), debug_symbols);
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"embedderName\0")),
            embedder_name,
        );
        ObjectSerializer::add_field::<
            unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>,
            VectorResolvedBreakpoint,
            ProtocolTypeTraitsVector<VectorResolvedBreakpoint>,
        >(serializer, make_span::<20>(rt::literal(b"resolvedBreakpoints\0")), resolved_breakpoints);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Debugger.scriptParsed".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn flush(this: *mut Self) { FrontendChannel::flush_protocol_notifications((*this).frontend_channel); }

    pub unsafe fn send_raw_notification(
        this: *mut Self,
        mut notification: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _notification = rt::guard(&raw mut notification);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut notification),
        );
    }
}

// --------------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl {
    pub base: DomainDispatcher,
    pub m_backend: *mut Backend,
}

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) {
        DomainDispatcher::construct(this as *mut DomainDispatcher, frontend_channel);
        (*this).base.vptr = rt::table!(DOMAIN_DISPATCHER_IMPL_VTABLE);
        (*this).m_backend = backend;
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DomainDispatcherImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DomainDispatcher::destroy(this as *mut DomainDispatcher); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImplVtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub dispatch: unsafe fn(*mut DomainDispatcherImpl, span<u8, *const u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainDispatcherImplVtable {
            destroy: DomainDispatcherImpl::destroy,
            delete: |p0| unsafe {
                DomainDispatcherImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            dispatch: DomainDispatcherImpl::dispatch,
        },
    },));

rt::forward!(DomainDispatcherImpl as ConstructWithFrontendChannel<Backend>: construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) = Self::construct);
rt::forward!(DomainDispatcherImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8, *const u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        let commands = rt::new_at(
            rt::operator_new(size_of::<VectorU8Pair>()) as *mut VectorU8Pair,
            VectorU8Pair::from_initializer_list_initializer_list_5(InitializerListU8::of(&[
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"continueToLocation".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::continue_to_location
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disassembleWasmModule".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::disassemble_wasm_module
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"evaluateOnCallFrame".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::evaluate_on_call_frame
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getPossibleBreakpoints".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_possible_breakpoints
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getScriptSource".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_script_source
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getStackTrace".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_stack_trace
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getWasmBytecode".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_wasm_bytecode
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"nextWasmDisassemblyChunk".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::next_wasm_disassembly_chunk
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"pause".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::pause as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"pauseOnAsyncCall".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::pause_on_async_call
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"removeBreakpoint".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::remove_breakpoint
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"restartFrame".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::restart_frame as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"resume".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::resume as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"searchInContent".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::search_in_content
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setAsyncCallStackDepth".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_async_call_stack_depth
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBlackboxExecutionContexts".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_blackbox_execution_contexts
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBlackboxPatterns".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_blackbox_patterns
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBlackboxedRanges".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_blackboxed_ranges
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpoint".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoint as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpointByUrl".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoint_by_url
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpointOnFunctionCall".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoint_on_function_call
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpointsActive".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoints_active
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setInstrumentationBreakpoint".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_instrumentation_breakpoint
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setPauseOnExceptions".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_pause_on_exceptions
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setReturnValue".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_return_value
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setScriptSource".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_script_source
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setSkipAllPauses".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_skip_all_pauses
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setVariableValue".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_variable_value
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stepInto".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::step_into as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stepOut".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::step_out as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stepOver".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::step_over as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
            ])),
        );
        *COMMAND_BY_NAME_COMMANDS.p() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value_member_2(*COMMAND_BY_NAME_COMMANDS.p(), command_name, rt::zeroed!(rt::MemberFn))
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<*mut VectorU8Pair> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        let handler = command_by_name(command_name);
        if handler.is_none() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueToLocationParams {
    pub location: unique_ptr<Location, default_delete<Location>>,
    pub target_call_frames: OptionalString16,
}

impl ContinueToLocationParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            location: unique_ptr::<Location, default_delete<Location>>::new(),
            target_call_frames: OptionalString16::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).target_call_frames);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).location);
    }
}

impl rt::Destroy for ContinueToLocationParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContinueToLocationParams) { ContinueToLocationParams::destroy(this) }
}

impl ContinueToLocationParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ContinueToLocationParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"location".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ContinueToLocationParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"targetCallFrames".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ContinueToLocationParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueToLocationParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ContinueToLocationParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ContinueToLocationParams)).location,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueToLocationParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ContinueToLocationParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ContinueToLocationParams)).target_call_frames,
        )
    }
}

pub static CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn continue_to_location(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(ContinueToLocationParams, params = ContinueToLocationParams::new());
        if !DeserializableProtocolObject::<ContinueToLocationParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8DebuggerAgentImpl::continue_to_location(
                response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut params.location),
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.target_call_frames);
                    t.live()
                },
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::disable(response, (*this).m_backend as *mut V8DebuggerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableParams {
    pub max_scripts_cache_size: optional<f64>,
}

impl EnableParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { max_scripts_cache_size: optional::<f64>::new_f64() } }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EnableParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> {
            __data: c"maxScriptsCacheSize".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(EnableParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EnableParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<f64>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EnableParams)).max_scripts_cache_size,
        )
    }
}

pub static ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = EnableParams::new();
        if !DeserializableProtocolObject::<EnableParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_debugger_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::enable(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.max_scripts_cache_size,
            &raw mut out_debugger_id,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<11>(rt::literal(b"debuggerId\0")),
                    &raw const out_debugger_id,
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParams {
    pub call_frame_id: String16,
    pub expression: String16,
    pub object_group: OptionalString16,
    pub include_command_line_api: optional<bool>,
    pub silent: optional<bool>,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
    pub throw_on_side_effect: optional<bool>,
    pub timeout: optional<f64>,
    pub scope_number: optional<i32>,
}

impl EvaluateOnCallFrameParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).call_frame_id = String16::new();
        (*this).expression = String16::new();
        (*this).object_group = OptionalString16::new();
        (*this).include_command_line_api = optional::<bool>::new_bool();
        (*this).silent = optional::<bool>::new_bool();
        (*this).return_by_value = optional::<bool>::new_bool();
        (*this).generate_preview = optional::<bool>::new_bool();
        (*this).throw_on_side_effect = optional::<bool>::new_bool();
        (*this).timeout = optional::<f64>::new_f64();
        (*this).scope_number = optional::<i32>::new_2();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).object_group);
        String16::destroy(&raw mut (*this).expression);
        String16::destroy(&raw mut (*this).call_frame_id);
    }
}

impl rt::Destroy for EvaluateOnCallFrameParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut EvaluateOnCallFrameParams) { EvaluateOnCallFrameParams::destroy(this) }
}

impl EvaluateOnCallFrameParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EvaluateOnCallFrameParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 10]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"callFrameId".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"expression".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"generatePreview".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"includeCommandLineAPI".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectGroup".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"returnByValue".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scopeNumber".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_7::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"silent".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_8::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"throwOnSideEffect".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_9::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"timeout".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_10::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).call_frame_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).expression,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).generate_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).include_command_line_api,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).object_group,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).return_by_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).scope_number,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).silent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).throw_on_side_effect,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<f64>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateOnCallFrameParams)).timeout,
        )
    }
}

pub static EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn evaluate_on_call_frame(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = EvaluateOnCallFrameParams::construct());
        if !DeserializableProtocolObject::<EvaluateOnCallFrameParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, out_result = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8DebuggerAgentImpl::evaluate_on_call_frame(
                response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                &raw const (*params).call_frame_id,
                &raw const (*params).expression,
                {
                    OptionalString16::construct_move(t.p(), &raw mut (*params).object_group);
                    t.live()
                },
                (*params).include_command_line_api,
                (*params).silent,
                (*params).return_by_value,
                (*params).generate_preview,
                (*params).throw_on_side_effect,
                (*params).timeout,
                (*params).scope_number,
                &raw mut out_result,
                &raw mut out_exception_details,
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<RemoteObject, default_delete<RemoteObject>>,
                    RemoteObject,
                    ProtocolTypeTraits<RemoteObject>,
                >(serializer, make_span::<7>(rt::literal(b"result\0")), out_result);
                ObjectSerializer::add_field::<
                    unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
                    ExceptionDetails,
                    ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPossibleBreakpointsParams {
    pub start: unique_ptr<Location, default_delete<Location>>,
    pub end: unique_ptr<Location, default_delete<Location>>,
    pub restrict_to_function: optional<bool>,
}

impl GetPossibleBreakpointsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            start: unique_ptr::<Location, default_delete<Location>>::new(),
            end: unique_ptr::<Location, default_delete<Location>>::new(),
            restrict_to_function: optional::<bool>::new_bool(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).end);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).start);
    }
}

impl rt::Destroy for GetPossibleBreakpointsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPossibleBreakpointsParams) { GetPossibleBreakpointsParams::destroy(this) }
}

impl GetPossibleBreakpointsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetPossibleBreakpointsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"end".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(GetPossibleBreakpointsParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"restrictToFunction".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(GetPossibleBreakpointsParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"start".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(GetPossibleBreakpointsParamsDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPossibleBreakpointsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetPossibleBreakpointsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetPossibleBreakpointsParams)).end,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPossibleBreakpointsParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl GetPossibleBreakpointsParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetPossibleBreakpointsParams)).restrict_to_function,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPossibleBreakpointsParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl GetPossibleBreakpointsParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetPossibleBreakpointsParams)).start,
        )
    }
}

pub static GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_possible_breakpoints(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetPossibleBreakpointsParams, params = GetPossibleBreakpointsParams::new());
        if !DeserializableProtocolObject::<GetPossibleBreakpointsParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>, out_locations = unique_ptr::<VectorBreakLocation, default_delete<VectorBreakLocation>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::get_possible_breakpoints(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut params.start),
            unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut params.end),
            params.restrict_to_function,
            &raw mut out_locations,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>,
                    VectorBreakLocation,
                    ProtocolTypeTraitsVector<VectorBreakLocation>,
                >(serializer, make_span::<10>(rt::literal(b"locations\0")), out_locations);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetScriptSourceParams {
    pub script_id: String16,
}

impl GetScriptSourceParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).script_id); }
}

impl rt::Destroy for GetScriptSourceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetScriptSourceParams) { GetScriptSourceParams::destroy(this) }
}

impl GetScriptSourceParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetScriptSourceParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(GetScriptSourceParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetScriptSourceParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetScriptSourceParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut GetScriptSourceParams)).script_id)
    }
}

pub static GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_script_source(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetScriptSourceParams, params = GetScriptSourceParams::new());
        if !DeserializableProtocolObject::<GetScriptSourceParams>::deserialize_with_value(deserializer, &raw mut params)
        {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_script_source = String16::new());
        rt::scoped!(OptionalBinary, out_bytecode = OptionalBinary::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::get_script_source(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.script_id,
            &raw mut out_script_source,
            &raw mut out_bytecode,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<13>(rt::literal(b"scriptSource\0")),
                    &raw const out_script_source,
                );
                ObjectSerializer::add_field_optional_2::<Binary, ProtocolTypeTraitsBinary>(
                    serializer,
                    make_span::<9>(rt::literal(b"bytecode\0")),
                    &raw const out_bytecode,
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassembleWasmModuleParams {
    pub script_id: String16,
}

impl DisassembleWasmModuleParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).script_id); }
}

impl rt::Destroy for DisassembleWasmModuleParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisassembleWasmModuleParams) { DisassembleWasmModuleParams::destroy(this) }
}

impl DisassembleWasmModuleParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(DisassembleWasmModuleParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(DisassembleWasmModuleParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassembleWasmModuleParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DisassembleWasmModuleParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut DisassembleWasmModuleParams)).script_id,
        )
    }
}

pub static DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn disassemble_wasm_module(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(DisassembleWasmModuleParams, params = DisassembleWasmModuleParams::new());
        if !DeserializableProtocolObject::<DisassembleWasmModuleParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(OptionalString16, out_stream_id = OptionalString16::new());
        let mut out_total_number_of_lines: i32 = 0;
        rt::scoped!(
            UniquePtrI32VectorDefaultDelete,
            out_function_body_offsets = UniquePtrI32VectorDefaultDelete::new()
        );
        rt::scoped!(unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>, out_chunk = unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::disassemble_wasm_module(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.script_id,
            &raw mut out_stream_id,
            &raw mut out_total_number_of_lines,
            &raw mut out_function_body_offsets,
            &raw mut out_chunk,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<9>(rt::literal(b"streamId\0")),
                    &raw const out_stream_id,
                );
                ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
                    serializer,
                    make_span::<19>(rt::literal(b"totalNumberOfLines\0")),
                    &raw const out_total_number_of_lines,
                );
                ObjectSerializer::add_field::<
                    UniquePtrI32VectorDefaultDelete,
                    vector<i32, allocator<i32>>,
                    ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>,
                >(
                    serializer, make_span::<20>(rt::literal(b"functionBodyOffsets\0")), out_function_body_offsets
                );
                ObjectSerializer::add_field::<
                    unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
                    WasmDisassemblyChunk,
                    ProtocolTypeTraits<WasmDisassemblyChunk>,
                >(serializer, make_span::<6>(rt::literal(b"chunk\0")), out_chunk);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextWasmDisassemblyChunkParams {
    pub stream_id: String16,
}

impl NextWasmDisassemblyChunkParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { stream_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).stream_id); }
}

impl rt::Destroy for NextWasmDisassemblyChunkParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut NextWasmDisassemblyChunkParams) { NextWasmDisassemblyChunkParams::destroy(this) }
}

impl NextWasmDisassemblyChunkParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(NextWasmDisassemblyChunkParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"streamId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(NextWasmDisassemblyChunkParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextWasmDisassemblyChunkParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl NextWasmDisassemblyChunkParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut NextWasmDisassemblyChunkParams)).stream_id,
        )
    }
}

pub static NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn next_wasm_disassembly_chunk(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(NextWasmDisassemblyChunkParams, params = NextWasmDisassemblyChunkParams::new());
        if !DeserializableProtocolObject::<NextWasmDisassemblyChunkParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>, out_chunk = unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::next_wasm_disassembly_chunk(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.stream_id,
            &raw mut out_chunk,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
                    WasmDisassemblyChunk,
                    ProtocolTypeTraits<WasmDisassemblyChunk>,
                >(serializer, make_span::<6>(rt::literal(b"chunk\0")), out_chunk);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetWasmBytecodeParams {
    pub script_id: String16,
}

impl GetWasmBytecodeParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).script_id); }
}

impl rt::Destroy for GetWasmBytecodeParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetWasmBytecodeParams) { GetWasmBytecodeParams::destroy(this) }
}

impl GetWasmBytecodeParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetWasmBytecodeParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(GetWasmBytecodeParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetWasmBytecodeParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetWasmBytecodeParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut GetWasmBytecodeParams)).script_id)
    }
}

pub static GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_wasm_bytecode(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetWasmBytecodeParams, params = GetWasmBytecodeParams::new());
        if !DeserializableProtocolObject::<GetWasmBytecodeParams>::deserialize_with_value(deserializer, &raw mut params)
        {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(Binary, out_bytecode = Binary::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::get_wasm_bytecode(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.script_id,
            &raw mut out_bytecode,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const Binary, Binary, ProtocolTypeTraitsBinary>(
                    serializer,
                    make_span::<9>(rt::literal(b"bytecode\0")),
                    &raw const out_bytecode,
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetStackTraceParams {
    pub stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
}

impl GetStackTraceParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { stack_trace_id: unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::destroy::<(), (), ()>(
            &raw mut (*this).stack_trace_id,
        );
    }
}

impl rt::Destroy for GetStackTraceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetStackTraceParams) { GetStackTraceParams::destroy(this) }
}

impl GetStackTraceParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetStackTraceParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"stackTraceId".as_ptr(), __size: 12, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(GetStackTraceParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetStackTraceParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetStackTraceParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTraceId, default_delete<StackTraceId>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetStackTraceParams)).stack_trace_id,
        )
    }
}

pub static GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_stack_trace(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetStackTraceParams, params = GetStackTraceParams::new());
        if !DeserializableProtocolObject::<GetStackTraceParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, out_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::get_stack_trace(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new_move(&raw mut params.stack_trace_id),
            &raw mut out_stack_trace,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<StackTrace, default_delete<StackTrace>>,
                    StackTrace,
                    ProtocolTypeTraits<StackTrace>,
                >(serializer, make_span::<11>(rt::literal(b"stackTrace\0")), out_stack_trace);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }

    pub unsafe fn pause(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::pause(response, (*this).m_backend as *mut V8DebuggerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseOnAsyncCallParams {
    pub parent_stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
}

impl PauseOnAsyncCallParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { parent_stack_trace_id: unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::destroy::<(), (), ()>(
            &raw mut (*this).parent_stack_trace_id,
        );
    }
}

impl rt::Destroy for PauseOnAsyncCallParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseOnAsyncCallParams) { PauseOnAsyncCallParams::destroy(this) }
}

impl PauseOnAsyncCallParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(PauseOnAsyncCallParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> {
            __data: c"parentStackTraceId".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(PauseOnAsyncCallParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseOnAsyncCallParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PauseOnAsyncCallParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTraceId, default_delete<StackTraceId>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PauseOnAsyncCallParams)).parent_stack_trace_id,
        )
    }
}

pub static PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn pause_on_async_call(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(PauseOnAsyncCallParams, params = PauseOnAsyncCallParams::new());
        if !DeserializableProtocolObject::<PauseOnAsyncCallParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::pause_on_async_call(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new_move(&raw mut params.parent_stack_trace_id),
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveBreakpointParams {
    pub breakpoint_id: String16,
}

impl RemoveBreakpointParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { breakpoint_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).breakpoint_id); }
}

impl rt::Destroy for RemoveBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemoveBreakpointParams) { RemoveBreakpointParams::destroy(this) }
}

impl RemoveBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RemoveBreakpointParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"breakpointId".as_ptr(), __size: 12, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(RemoveBreakpointParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveBreakpointParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RemoveBreakpointParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoveBreakpointParams)).breakpoint_id,
        )
    }
}

pub static REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn remove_breakpoint(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RemoveBreakpointParams, params = RemoveBreakpointParams::new());
        if !DeserializableProtocolObject::<RemoveBreakpointParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::remove_breakpoint(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.breakpoint_id,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestartFrameParams {
    pub call_frame_id: String16,
    pub mode: OptionalString16,
}

impl RestartFrameParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { call_frame_id: String16::new(), mode: OptionalString16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).mode);
        String16::destroy(&raw mut (*this).call_frame_id);
    }
}

impl rt::Destroy for RestartFrameParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RestartFrameParams) { RestartFrameParams::destroy(this) }
}

impl RestartFrameParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RestartFrameParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"callFrameId".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(RestartFrameParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"mode".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RestartFrameParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestartFrameParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RestartFrameParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut RestartFrameParams)).call_frame_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestartFrameParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl RestartFrameParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RestartFrameParams)).mode,
        )
    }
}

pub static RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn restart_frame(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RestartFrameParams, params = RestartFrameParams::new());
        if !DeserializableProtocolObject::<RestartFrameParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>, out_call_frames = unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::new());
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, out_async_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new());
        rt::scoped!(unique_ptr<StackTraceId, default_delete<StackTraceId>>, out_async_stack_trace_id = unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8DebuggerAgentImpl::restart_frame(
                response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                &raw const params.call_frame_id,
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.mode);
                    t.live()
                },
                &raw mut out_call_frames,
                &raw mut out_async_stack_trace,
                &raw mut out_async_stack_trace_id,
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
                    VectorCallFrame,
                    ProtocolTypeTraitsVector<VectorCallFrame>,
                >(serializer, make_span::<11>(rt::literal(b"callFrames\0")), out_call_frames);
                ObjectSerializer::add_field::<
                    unique_ptr<StackTrace, default_delete<StackTrace>>,
                    StackTrace,
                    ProtocolTypeTraits<StackTrace>,
                >(serializer, make_span::<16>(rt::literal(b"asyncStackTrace\0")), out_async_stack_trace);
                ObjectSerializer::add_field::<
                    unique_ptr<StackTraceId, default_delete<StackTraceId>>,
                    StackTraceId,
                    ProtocolTypeTraits<StackTraceId>,
                >(
                    serializer, make_span::<18>(rt::literal(b"asyncStackTraceId\0")), out_async_stack_trace_id
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeParams {
    pub terminate_on_resume: optional<bool>,
}

impl ResumeParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { terminate_on_resume: optional::<bool>::new_bool() } }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ResumeParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> {
            __data: c"terminateOnResume".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(ResumeParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ResumeParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ResumeParams)).terminate_on_resume,
        )
    }
}

pub static RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn resume(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = ResumeParams::new();
        if !DeserializableProtocolObject::<ResumeParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::resume(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.terminate_on_resume,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParams {
    pub script_id: String16,
    pub query: String16,
    pub case_sensitive: optional<bool>,
    pub is_regex: optional<bool>,
}

impl SearchInContentParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_id: String16::new(),
            query: String16::new(),
            case_sensitive: optional::<bool>::new_bool(),
            is_regex: optional::<bool>::new_bool(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).query);
        String16::destroy(&raw mut (*this).script_id);
    }
}

impl rt::Destroy for SearchInContentParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SearchInContentParams) { SearchInContentParams::destroy(this) }
}

impl SearchInContentParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SearchInContentParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"caseSensitive".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"isRegex".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"query".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SearchInContentParams)).case_sensitive,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SearchInContentParams)).is_regex,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut SearchInContentParams)).query)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut SearchInContentParams)).script_id)
    }
}

pub static SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn search_in_content(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SearchInContentParams, params = SearchInContentParams::new());
        if !DeserializableProtocolObject::<SearchInContentParams>::deserialize_with_value(deserializer, &raw mut params)
        {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>, out_result = unique_ptr::<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::search_in_content(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.script_id,
            &raw const params.query,
            params.case_sensitive,
            params.is_regex,
            &raw mut out_result,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>,
                    VectorSearchMatch_2,
                    ProtocolTypeTraitsVector<VectorSearchMatch_2>,
                >(serializer, make_span::<7>(rt::literal(b"result\0")), out_result);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetAsyncCallStackDepthParams {
    pub max_depth: i32,
}

impl SetAsyncCallStackDepthParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetAsyncCallStackDepthParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"maxDepth".as_ptr(), __size: 8, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(SetAsyncCallStackDepthParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetAsyncCallStackDepthParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetAsyncCallStackDepthParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut SetAsyncCallStackDepthParams)).max_depth)
    }
}

pub static SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_async_call_stack_depth(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetAsyncCallStackDepthParams);
        if !DeserializableProtocolObject::<SetAsyncCallStackDepthParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_async_call_stack_depth(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.max_depth,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxExecutionContextsParams {
    pub unique_ids: UniquePtrString16Vector,
}

impl SetBlackboxExecutionContextsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { unique_ids: UniquePtrString16Vector::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrString16Vector::destroy_4(&raw mut (*this).unique_ids); }
}

impl rt::Destroy for SetBlackboxExecutionContextsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBlackboxExecutionContextsParams) {
        SetBlackboxExecutionContextsParams::destroy(this)
    }
}

impl SetBlackboxExecutionContextsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBlackboxExecutionContextsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"uniqueIds".as_ptr(), __size: 9, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(SetBlackboxExecutionContextsParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxExecutionContextsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBlackboxExecutionContextsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrString16Vector>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBlackboxExecutionContextsParams)).unique_ids,
        )
    }
}

pub static SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_blackbox_execution_contexts(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBlackboxExecutionContextsParams, params = SetBlackboxExecutionContextsParams::new());
        if !DeserializableProtocolObject::<SetBlackboxExecutionContextsParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_blackbox_execution_contexts(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            UniquePtrString16Vector::new_move(&raw mut params.unique_ids),
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxPatternsParams {
    pub patterns: UniquePtrString16Vector,
    pub skip_anonymous: optional<bool>,
}

impl SetBlackboxPatternsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { patterns: UniquePtrString16Vector::new(), skip_anonymous: optional::<bool>::new_bool() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrString16Vector::destroy_4(&raw mut (*this).patterns); }
}

impl rt::Destroy for SetBlackboxPatternsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBlackboxPatternsParams) { SetBlackboxPatternsParams::destroy(this) }
}

impl SetBlackboxPatternsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBlackboxPatternsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"patterns".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetBlackboxPatternsParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"skipAnonymous".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(SetBlackboxPatternsParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxPatternsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBlackboxPatternsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrString16Vector>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBlackboxPatternsParams)).patterns,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxPatternsParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBlackboxPatternsParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBlackboxPatternsParams)).skip_anonymous,
        )
    }
}

pub static SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_blackbox_patterns(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBlackboxPatternsParams, params = SetBlackboxPatternsParams::new());
        if !DeserializableProtocolObject::<SetBlackboxPatternsParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_blackbox_patterns(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            UniquePtrString16Vector::new_move(&raw mut params.patterns),
            params.skip_anonymous,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxedRangesParams {
    pub script_id: String16,
    pub positions: unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>>,
}

impl SetBlackboxedRangesParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_id: String16::new(),
            positions: unique_ptr::<VectorScriptPosition, default_delete<VectorScriptPosition>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<VectorScriptPosition, default_delete<VectorScriptPosition>>::destroy_4(&raw mut (*this).positions);
        String16::destroy(&raw mut (*this).script_id);
    }
}

impl rt::Destroy for SetBlackboxedRangesParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBlackboxedRangesParams) { SetBlackboxedRangesParams::destroy(this) }
}

impl SetBlackboxedRangesParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBlackboxedRangesParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"positions".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetBlackboxedRangesParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetBlackboxedRangesParamsDeserializerDescriptorClosure::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxedRangesParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBlackboxedRangesParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<
            unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>>,
        >::deserialize(__state, &raw mut (*(__obj as *mut SetBlackboxedRangesParams)).positions)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxedRangesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBlackboxedRangesParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBlackboxedRangesParams)).script_id,
        )
    }
}

pub static SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_blackboxed_ranges(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBlackboxedRangesParams, params = SetBlackboxedRangesParams::new());
        if !DeserializableProtocolObject::<SetBlackboxedRangesParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_blackboxed_ranges(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.script_id,
            unique_ptr::<VectorScriptPosition, default_delete<VectorScriptPosition>>::new_move(
                &raw mut params.positions,
            ),
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointParams {
    pub location: unique_ptr<Location, default_delete<Location>>,
    pub condition: OptionalString16,
}

impl SetBreakpointParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { location: unique_ptr::<Location, default_delete<Location>>::new(), condition: OptionalString16::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).condition);
        unique_ptr::<Location, default_delete<Location>>::destroy::<(), (), ()>(&raw mut (*this).location);
    }
}

impl rt::Destroy for SetBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBreakpointParams) { SetBreakpointParams::destroy(this) }
}

impl SetBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"condition".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SetBreakpointParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"location".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetBreakpointParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointParams)).condition,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBreakpointParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointParams)).location,
        )
    }
}

pub static SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoint(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBreakpointParams, params = SetBreakpointParams::new());
        if !DeserializableProtocolObject::<SetBreakpointParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<Location, default_delete<Location>>, out_actual_location = unique_ptr::<Location, default_delete<Location>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8DebuggerAgentImpl::set_breakpoint(
                response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut params.location),
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.condition);
                    t.live()
                },
                &raw mut out_breakpoint_id,
                &raw mut out_actual_location,
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<13>(rt::literal(b"breakpointId\0")),
                    &raw const out_breakpoint_id,
                );
                ObjectSerializer::add_field::<
                    unique_ptr<Location, default_delete<Location>>,
                    Location,
                    ProtocolTypeTraits<Location>,
                >(serializer, make_span::<15>(rt::literal(b"actualLocation\0")), out_actual_location);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetInstrumentationBreakpointParams {
    pub instrumentation: String16,
}

impl SetInstrumentationBreakpointParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { instrumentation: String16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).instrumentation); }
}

impl rt::Destroy for SetInstrumentationBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetInstrumentationBreakpointParams) {
        SetInstrumentationBreakpointParams::destroy(this)
    }
}

impl SetInstrumentationBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetInstrumentationBreakpointParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"instrumentation".as_ptr(), __size: 15, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(SetInstrumentationBreakpointParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetInstrumentationBreakpointParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetInstrumentationBreakpointParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetInstrumentationBreakpointParams)).instrumentation,
        )
    }
}

pub static SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_instrumentation_breakpoint(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetInstrumentationBreakpointParams, params = SetInstrumentationBreakpointParams::new());
        if !DeserializableProtocolObject::<SetInstrumentationBreakpointParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_instrumentation_breakpoint(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.instrumentation,
            &raw mut out_breakpoint_id,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<13>(rt::literal(b"breakpointId\0")),
                    &raw const out_breakpoint_id,
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParams {
    pub line_number: i32,
    pub url: OptionalString16,
    pub url_regex: OptionalString16,
    pub script_hash: OptionalString16,
    pub column_number: optional<i32>,
    pub condition: OptionalString16,
}

impl SetBreakpointByUrlParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).url = OptionalString16::new();
        (*this).url_regex = OptionalString16::new();
        (*this).script_hash = OptionalString16::new();
        (*this).column_number = optional::<i32>::new_2();
        (*this).condition = OptionalString16::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).condition);
        OptionalString16::destroy(&raw mut (*this).script_hash);
        OptionalString16::destroy(&raw mut (*this).url_regex);
        OptionalString16::destroy(&raw mut (*this).url);
    }
}

impl rt::Destroy for SetBreakpointByUrlParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBreakpointByUrlParams) { SetBreakpointByUrlParams::destroy(this) }
}

impl SetBreakpointByUrlParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointByUrlParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"columnNumber".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"condition".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"lineNumber".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptHash".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"url".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"urlRegex".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_6::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointByUrlParams)).column_number,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointByUrlParams)).condition,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut SetBreakpointByUrlParams)).line_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointByUrlParams)).script_hash,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointByUrlParams)).url,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointByUrlParams)).url_regex,
        )
    }
}

pub static SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoint_by_url(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = SetBreakpointByUrlParams::construct());
        if !DeserializableProtocolObject::<SetBreakpointByUrlParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<VectorLocation, default_delete<VectorLocation>>, out_locations = unique_ptr::<VectorLocation, default_delete<VectorLocation>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            rt::temp!(t_2, OptionalString16);
            rt::temp!(t_3, OptionalString16);
            rt::temp!(t_4, OptionalString16);
            rt::temp!(t_5, String16);
            V8DebuggerAgentImpl::set_breakpoint_by_url(
                response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                (*params).line_number,
                {
                    OptionalString16::construct_move(t.p(), &raw mut (*params).url);
                    t.live()
                },
                {
                    OptionalString16::construct_move(t_2.p(), &raw mut (*params).url_regex);
                    t_2.live()
                },
                {
                    OptionalString16::construct_move(t_3.p(), &raw mut (*params).script_hash);
                    t_3.live()
                },
                (*params).column_number,
                {
                    OptionalString16::construct_move(t_4.p(), &raw mut (*params).condition);
                    t_4.live()
                },
                {
                    convert_associated_data(t_5.p(), Dispatchable::associated_data(dispatchable));
                    t_5.live()
                },
                &raw mut out_breakpoint_id,
                &raw mut out_locations,
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<13>(rt::literal(b"breakpointId\0")),
                    &raw const out_breakpoint_id,
                );
                ObjectSerializer::add_field::<
                    unique_ptr<VectorLocation, default_delete<VectorLocation>>,
                    VectorLocation,
                    ProtocolTypeTraitsVector<VectorLocation>,
                >(serializer, make_span::<10>(rt::literal(b"locations\0")), out_locations);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointOnFunctionCallParams {
    pub object_id: String16,
    pub condition: OptionalString16,
}

impl SetBreakpointOnFunctionCallParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_id: String16::new(), condition: OptionalString16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).condition);
        String16::destroy(&raw mut (*this).object_id);
    }
}

impl rt::Destroy for SetBreakpointOnFunctionCallParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBreakpointOnFunctionCallParams) { SetBreakpointOnFunctionCallParams::destroy(this) }
}

impl SetBreakpointOnFunctionCallParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointOnFunctionCallParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 2],
> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"condition".as_ptr(), __size: 9, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointOnFunctionCallParams)).condition,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetBreakpointOnFunctionCallParams)).object_id,
        )
    }
}

pub static SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoint_on_function_call(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBreakpointOnFunctionCallParams, params = SetBreakpointOnFunctionCallParams::new());
        if !DeserializableProtocolObject::<SetBreakpointOnFunctionCallParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8DebuggerAgentImpl::set_breakpoint_on_function_call(
                response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                &raw const params.object_id,
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.condition);
                    t.live()
                },
                &raw mut out_breakpoint_id,
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<13>(rt::literal(b"breakpointId\0")),
                    &raw const out_breakpoint_id,
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointsActiveParams {
    pub active: bool,
}

impl SetBreakpointsActiveParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointsActiveParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"active".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SetBreakpointsActiveParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointsActiveParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointsActiveParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, &raw mut (*(__obj as *mut SetBreakpointsActiveParams)).active)
    }
}

pub static SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoints_active(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetBreakpointsActiveParams);
        if !DeserializableProtocolObject::<SetBreakpointsActiveParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_breakpoints_active(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.active,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPauseOnExceptionsParams {
    pub state: String16,
}

impl SetPauseOnExceptionsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: String16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).state); }
}

impl rt::Destroy for SetPauseOnExceptionsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPauseOnExceptionsParams) { SetPauseOnExceptionsParams::destroy(this) }
}

impl SetPauseOnExceptionsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetPauseOnExceptionsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"state".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SetPauseOnExceptionsParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPauseOnExceptionsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetPauseOnExceptionsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut SetPauseOnExceptionsParams)).state)
    }
}

pub static SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_pause_on_exceptions(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetPauseOnExceptionsParams, params = SetPauseOnExceptionsParams::new());
        if !DeserializableProtocolObject::<SetPauseOnExceptionsParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_pause_on_exceptions(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.state,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetReturnValueParams {
    pub new_value: unique_ptr<CallArgument, default_delete<CallArgument>>,
}

impl SetReturnValueParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { new_value: unique_ptr::<CallArgument, default_delete<CallArgument>>::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CallArgument, default_delete<CallArgument>>::destroy::<(), (), ()>(&raw mut (*this).new_value);
    }
}

impl rt::Destroy for SetReturnValueParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetReturnValueParams) { SetReturnValueParams::destroy(this) }
}

impl SetReturnValueParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetReturnValueParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"newValue".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SetReturnValueParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetReturnValueParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetReturnValueParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CallArgument, default_delete<CallArgument>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetReturnValueParams)).new_value,
        )
    }
}

pub static SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_return_value(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetReturnValueParams, params = SetReturnValueParams::new());
        if !DeserializableProtocolObject::<SetReturnValueParams>::deserialize_with_value(deserializer, &raw mut params)
        {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_return_value(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr::<CallArgument, default_delete<CallArgument>>::new_move(&raw mut params.new_value),
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParams {
    pub script_id: String16,
    pub script_source: String16,
    pub dry_run: optional<bool>,
    pub allow_top_frame_editing: optional<bool>,
}

impl SetScriptSourceParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_id: String16::new(),
            script_source: String16::new(),
            dry_run: optional::<bool>::new_bool(),
            allow_top_frame_editing: optional::<bool>::new_bool(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).script_source);
        String16::destroy(&raw mut (*this).script_id);
    }
}

impl rt::Destroy for SetScriptSourceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetScriptSourceParams) { SetScriptSourceParams::destroy(this) }
}

impl SetScriptSourceParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetScriptSourceParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"allowTopFrameEditing".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"dryRun".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptSource".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetScriptSourceParams)).allow_top_frame_editing,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetScriptSourceParams)).dry_run,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut SetScriptSourceParams)).script_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetScriptSourceParams)).script_source,
        )
    }
}

pub static SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_script_source(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetScriptSourceParams, params = SetScriptSourceParams::new());
        if !DeserializableProtocolObject::<SetScriptSourceParams>::deserialize_with_value(deserializer, &raw mut params)
        {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>, out_call_frames = unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::new());
        let mut out_stack_changed = optional::<bool>::new_bool();
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, out_async_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new());
        rt::scoped!(unique_ptr<StackTraceId, default_delete<StackTraceId>>, out_async_stack_trace_id = unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new());
        rt::scoped!(String16, out_status = String16::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_script_source(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.script_id,
            &raw const params.script_source,
            params.dry_run,
            params.allow_top_frame_editing,
            &raw mut out_call_frames,
            &raw mut out_stack_changed,
            &raw mut out_async_stack_trace,
            &raw mut out_async_stack_trace_id,
            &raw mut out_status,
            &raw mut out_exception_details,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
                    VectorCallFrame,
                    ProtocolTypeTraitsVector<VectorCallFrame>,
                >(serializer, make_span::<11>(rt::literal(b"callFrames\0")), out_call_frames);
                ObjectSerializer::add_field_optional::<bool, ProtocolTypeTraitsBool>(
                    serializer,
                    make_span::<13>(rt::literal(b"stackChanged\0")),
                    &raw const out_stack_changed,
                );
                ObjectSerializer::add_field::<
                    unique_ptr<StackTrace, default_delete<StackTrace>>,
                    StackTrace,
                    ProtocolTypeTraits<StackTrace>,
                >(serializer, make_span::<16>(rt::literal(b"asyncStackTrace\0")), out_async_stack_trace);
                ObjectSerializer::add_field::<
                    unique_ptr<StackTraceId, default_delete<StackTraceId>>,
                    StackTraceId,
                    ProtocolTypeTraits<StackTraceId>,
                >(
                    serializer, make_span::<18>(rt::literal(b"asyncStackTraceId\0")), out_async_stack_trace_id
                );
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<7>(rt::literal(b"status\0")),
                    &raw const out_status,
                );
                ObjectSerializer::add_field::<
                    unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
                    ExceptionDetails,
                    ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSkipAllPausesParams {
    pub skip: bool,
}

impl SetSkipAllPausesParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetSkipAllPausesParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"skip".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SetSkipAllPausesParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSkipAllPausesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetSkipAllPausesParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, &raw mut (*(__obj as *mut SetSkipAllPausesParams)).skip)
    }
}

pub static SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_skip_all_pauses(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetSkipAllPausesParams);
        if !DeserializableProtocolObject::<SetSkipAllPausesParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_skip_all_pauses(response, (*this).m_backend as *mut V8DebuggerAgentImpl, params.skip);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParams {
    pub scope_number: i32,
    pub variable_name: String16,
    pub new_value: unique_ptr<CallArgument, default_delete<CallArgument>>,
    pub call_frame_id: String16,
}

impl SetVariableValueParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            scope_number: 0,
            variable_name: String16::new(),
            new_value: unique_ptr::<CallArgument, default_delete<CallArgument>>::new(),
            call_frame_id: String16::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).call_frame_id);
        unique_ptr::<CallArgument, default_delete<CallArgument>>::destroy::<(), (), ()>(&raw mut (*this).new_value);
        String16::destroy(&raw mut (*this).variable_name);
    }
}

impl rt::Destroy for SetVariableValueParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetVariableValueParams) { SetVariableValueParams::destroy(this) }
}

impl SetVariableValueParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetVariableValueParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"callFrameId".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"newValue".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scopeNumber".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"variableName".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetVariableValueParams)).call_frame_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CallArgument, default_delete<CallArgument>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetVariableValueParams)).new_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut SetVariableValueParams)).scope_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetVariableValueParams)).variable_name,
        )
    }
}

pub static SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_variable_value(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetVariableValueParams, params = SetVariableValueParams::new());
        if !DeserializableProtocolObject::<SetVariableValueParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::set_variable_value(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.scope_number,
            &raw const params.variable_name,
            unique_ptr::<CallArgument, default_delete<CallArgument>>::new_move(&raw mut params.new_value),
            &raw const params.call_frame_id,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepIntoParams {
    pub break_on_async_call: optional<bool>,
    pub skip_list: unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>,
}

impl StepIntoParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            break_on_async_call: optional::<bool>::new_bool(),
            skip_list: unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::destroy_4(&raw mut (*this).skip_list);
    }
}

impl rt::Destroy for StepIntoParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut StepIntoParams) { StepIntoParams::destroy(this) }
}

impl StepIntoParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StepIntoParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"breakOnAsyncCall".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(StepIntoParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"skipList".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(StepIntoParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepIntoParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StepIntoParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StepIntoParams)).break_on_async_call,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepIntoParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StepIntoParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>>::deserialize(__state, &raw mut (*(__obj as *mut StepIntoParams)).skip_list)
    }
}

pub static STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn step_into(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(StepIntoParams, params = StepIntoParams::new());
        if !DeserializableProtocolObject::<StepIntoParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::step_into(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.break_on_async_call,
            unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new_move(&raw mut params.skip_list),
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }

    pub unsafe fn step_out(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::step_out(response, (*this).m_backend as *mut V8DebuggerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepOverParams {
    pub skip_list: unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>,
    pub enter_ranges: unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>,
}

impl StepOverParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            skip_list: unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new(),
            enter_ranges: unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::destroy_4(
            &raw mut (*this).enter_ranges,
        );
        unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::destroy_4(&raw mut (*this).skip_list);
    }
}

impl rt::Destroy for StepOverParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut StepOverParams) { StepOverParams::destroy(this) }
}

impl StepOverParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StepOverParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"enterRanges".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(StepOverParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"skipList".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(StepOverParamsDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepOverParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StepOverParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>>::deserialize(__state, &raw mut (*(__obj as *mut StepOverParams)).enter_ranges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepOverParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StepOverParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>>::deserialize(__state, &raw mut (*(__obj as *mut StepOverParams)).skip_list)
    }
}

pub static STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn step_over(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(StepOverParams, params = StepOverParams::new());
        if !DeserializableProtocolObject::<StepOverParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8DebuggerAgentImpl::step_over(
            response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new_move(&raw mut params.skip_list),
            unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new_move(
                &raw mut params.enter_ranges,
            ),
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> *const vector<PairU8SpanU8, allocator<PairU8SpanU8>> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects = rt::new_at(
            rt::operator_new(size_of::<vector<PairU8SpanU8, allocator<PairU8SpanU8>>>())
                as *mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>,
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::new(),
        );
        *SORTED_REDIRECTS_REDIRECTS.p() = redirects;
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<*mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>> =
    rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_frontend_channel::<Backend, DomainDispatcherImpl>(UberDispatcher::channel(uber), backend));
        UberDispatcher::wire_backend(
            uber,
            span_from(c"Debugger".as_ptr()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr::<
                unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>,
                DomainDispatcherImpl,
            >(&raw mut dispatcher),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/gen/src/inspector/protocol/Debugger.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
