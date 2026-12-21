// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Debugger.cpp, gen/src/inspector/protocol/Debugger.h

use std::ptr;
use crate::gen_::include::inspector::Debugger;
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, ExceptionDetails, RemoteObject, StackTrace, StackTraceId,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrI32VectorDefaultDelete, UniquePtrString16Vector, allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalBinary, OptionalString16, optional_2};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorBreakLocation, VectorCallFrame, VectorDebugSymbols, VectorLocation, VectorLocationRange,
    VectorResolvedBreakpoint, VectorScope, VectorScriptPosition, VectorSearchMatch_2, VectorU8PairMember,
    VectorU8PairU8, vector,
};
use crate::src::copies::lib::memory::make_unique_domain_dispatcher_impl_2;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{
    Binary, ProtocolTypeTraitsBinary, ProtocolTypeTraitsString16, convert_associated_data,
};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, ContainerSerializer, DeferredMessage, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptorField, DeserializerDescriptor_2, DeserializerState, New, ObjectSerializer, ProtocolObject,
    ProtocolTypeTraits, ProtocolTypeTraitsBool, ProtocolTypeTraitsF64, ProtocolTypeTraitsI32,
    ProtocolTypeTraitsOptional, ProtocolTypeTraitsUniquePtr, ProtocolTypeTraitsUniquePtrVectorUniquePtr,
    ProtocolTypeTraitsVector, v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub base: ProtocolObject<Location>,
    pub m_script_id: String16,
    pub m_line_number: i32,
    pub m_column_number: optional_2<i32>,
}

rt::derives!(Location, base: ProtocolObject<Location>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationBuilder<const STATE: i32> {
    pub m_result: unique_ptr<Location, default_delete<Location>>,
}

impl LocationBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<Location, default_delete<Location>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) -> Ptr<Self> {
        self.m_result.set_column_number(value);
        self.p()
    }
}

impl LocationBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<Location>()).cast::<Location>(),
                Location::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) -> Ptr<LocationBuilder<2>> {
        self.m_result.set_script_id(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> LocationBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<LocationBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for LocationBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocationBuilder<0>) { LocationBuilder::<0>::destroy(&*this) }
}

impl Location {
    #[inline]
    pub unsafe fn get_script_id(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_script_id.p()); }

    #[inline]
    pub unsafe fn get_line_number(&self) -> i32 { self.m_line_number }

    #[inline]
    pub unsafe fn get_column_number(&self, mut default_value: i32) -> i32 {
        self.m_column_number.value_or(default_value.p())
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
    type_info: ptr::null(),
    slots: LocationVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(ScriptPosition, base: ProtocolObject<ScriptPosition>);

impl ScriptPosition {
    #[inline]
    pub unsafe fn get_line_number(&self) -> i32 { self.m_line_number }

    #[inline]
    pub unsafe fn get_column_number(&self) -> i32 { self.m_column_number }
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
    type_info: ptr::null(),
    slots: ScriptPositionVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(LocationRange, base: ProtocolObject<LocationRange>);

impl LocationRange {
    #[inline]
    pub unsafe fn get_script_id(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_script_id.p()); }

    #[inline]
    pub unsafe fn get_start(&self) -> Ptr<ScriptPosition> { self.m_start.get() }

    #[inline]
    pub unsafe fn get_end(&self) -> Ptr<ScriptPosition> { self.m_end.get() }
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
    type_info: ptr::null(),
    slots: LocationRangeVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub m_can_be_restarted: optional_2<bool>,
}

rt::derives!(CallFrame, base: ProtocolObject<CallFrame>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameBuilder<const STATE: i32> {
    pub m_result: unique_ptr<CallFrame, default_delete<CallFrame>>,
}

impl CallFrameBuilder<126> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<CallFrame, default_delete<CallFrame>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_can_be_restarted(&self, value: bool) -> Ptr<Self> {
        self.m_result.set_can_be_restarted(value);
        self.p()
    }
}

impl CallFrameBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<CallFrame>()).cast::<CallFrame>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame_id(&self, value: Ptr<String16>) -> Ptr<CallFrameBuilder<2>> {
        self.m_result.set_call_frame_id(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> CallFrameBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<CallFrameBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for CallFrameBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFrameBuilder<0>) { CallFrameBuilder::<0>::destroy(&*this) }
}

impl CallFrame {
    #[inline]
    pub unsafe fn get_location(&self) -> Ptr<Location> { self.m_location.get() }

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
    type_info: ptr::null(),
    slots: CallFrameVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(Scope, base: ProtocolObject<Scope>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder<const STATE: i32> {
    pub m_result: unique_ptr<Scope, default_delete<Scope>>,
}

impl ScopeBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<Scope, default_delete<Scope>> { unique_ptr::new_move(self.m_result.p()) }
}

impl ScopeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<Scope>()).cast::<Scope>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) -> Ptr<ScopeBuilder<2>> {
        self.m_result.set_type(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ScopeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ScopeBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ScopeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeBuilder<0>) { ScopeBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: ScopeVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(SearchMatch, base_protocol_object: ProtocolObject<SearchMatch>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SearchMatch, default_delete<SearchMatch>>,
}

impl SearchMatchBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<SearchMatch, default_delete<SearchMatch>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl SearchMatchBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<SearchMatch>()).cast::<SearchMatch>(),
                SearchMatch::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: f64) -> Ptr<SearchMatchBuilder<2>> {
        self.m_result.set_line_number(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> SearchMatchBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<SearchMatchBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for SearchMatchBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SearchMatchBuilder<0>) { SearchMatchBuilder::<0>::destroy(&*this) }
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
            type_info: ptr::null(),
            slots: SearchMatchVtable {
                append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(SearchMatch, base_search_match) as isize),
            type_info: ptr::null(),
            slots: Debugger::SearchMatchVtable {
                append_serialized: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SearchMatch, base_search_match))
                        .cast::<SearchMatch>()
                        .append_serialized(Ptr::new(p1))
                },
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SearchMatch, base_search_match))
                        .cast::<SearchMatch>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SearchMatch, base_search_match))
                        .cast::<SearchMatch>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)).cast::<rt::c_void>(),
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
    pub m_column_number: optional_2<i32>,
    pub m_type: OptionalString16,
}

rt::derives!(BreakLocation, base: ProtocolObject<BreakLocation>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationBuilder<const STATE: i32> {
    pub m_result: unique_ptr<BreakLocation, default_delete<BreakLocation>>,
}

impl BreakLocationBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<BreakLocation, default_delete<BreakLocation>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) -> Ptr<Self> {
        self.m_result.set_column_number(value);
        self.p()
    }
}

impl BreakLocationBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<BreakLocation>()).cast::<BreakLocation>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) -> Ptr<BreakLocationBuilder<2>> {
        self.m_result.set_script_id(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> BreakLocationBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<BreakLocationBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for BreakLocationBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakLocationBuilder<0>) { BreakLocationBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: BreakLocationVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(WasmDisassemblyChunk, base: ProtocolObject<WasmDisassemblyChunk>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunkBuilder<const STATE: i32> {
    pub m_result: unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>,
}

impl WasmDisassemblyChunkBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl WasmDisassemblyChunkBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<WasmDisassemblyChunk>()).cast::<WasmDisassemblyChunk>(),
                WasmDisassemblyChunk::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_bytecode_offsets(
        &self,
        mut value: UniquePtrI32VectorDefaultDelete,
    ) -> Ptr<WasmDisassemblyChunkBuilder<4>> {
        let _value = rt::guard(value.p());
        self.m_result.set_bytecode_offsets(UniquePtrI32VectorDefaultDelete::new_move(value.p()));
        self.cast_state::<4>()
    }
}

impl<const STATE: i32> WasmDisassemblyChunkBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<WasmDisassemblyChunkBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for WasmDisassemblyChunkBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmDisassemblyChunkBuilder<0>) { WasmDisassemblyChunkBuilder::<0>::destroy(&*this) }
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
        type_info: ptr::null(),
        slots: WasmDisassemblyChunkVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(DebugSymbols, base: ProtocolObject<DebugSymbols>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbolsBuilder<const STATE: i32> {
    pub m_result: unique_ptr<DebugSymbols, default_delete<DebugSymbols>>,
}

impl DebugSymbolsBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<DebugSymbols, default_delete<DebugSymbols>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl DebugSymbolsBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<DebugSymbols>()).cast::<DebugSymbols>(),
                DebugSymbols::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<DebugSymbolsBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) -> Ptr<DebugSymbolsBuilder<2>> {
        self.m_result.set_type(value);
        self.cast_state()
    }
}

impl rt::Destroy for DebugSymbolsBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSymbolsBuilder<0>) { DebugSymbolsBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: DebugSymbolsVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(ResolvedBreakpoint, base: ProtocolObject<ResolvedBreakpoint>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpointBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>,
}

impl ResolvedBreakpointBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl ResolvedBreakpointBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<ResolvedBreakpoint>()).cast::<ResolvedBreakpoint>(),
                ResolvedBreakpoint::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_breakpoint_id(&self, value: Ptr<String16>) -> Ptr<ResolvedBreakpointBuilder<2>> {
        self.m_result.set_breakpoint_id(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ResolvedBreakpointBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ResolvedBreakpointBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ResolvedBreakpointBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResolvedBreakpointBuilder<0>) { ResolvedBreakpointBuilder::<0>::destroy(&*this) }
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
        type_info: ptr::null(),
        slots: ResolvedBreakpointVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl Location {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LocationVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCATION_VTABLE));
        self.m_script_id.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) { self.m_script_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) { self.m().m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) { self.m().m_column_number = optional_2::from_value_2(value); }
}

impl LocationBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) -> Ptr<LocationBuilder<6>> {
        self.m_result.set_line_number(value);
        self.cast_state::<6>()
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
            m_column_number: optional_2::new(),
        };
        this.vptr = Ptr::new(rt::table!(LOCATION_VTABLE));
        this.m_line_number = 0;
        this
    }
}

rt::forward!(Location as New: new() -> Self = Self::new);

impl ScriptPosition {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ScriptPositionVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) { ProtocolObject::<Self>::destroy(self); }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_line_number: 0, m_column_number: 0 };
        this.vptr = Ptr::new(rt::table!(SCRIPT_POSITION_VTABLE));
        this.m_line_number = 0;
        this.m_column_number = 0;
        this
    }
}

rt::forward!(ScriptPosition as New: new() -> Self = Self::new);

impl LocationRange {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LocationRangeVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCATION_RANGE_VTABLE));
        self.m_end.destroy::<(), (), (), ()>();
        self.m_start.destroy::<(), (), (), ()>();
        self.m_script_id.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_script_id: String16::new(),
            m_start: unique_ptr::new(),
            m_end: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(LOCATION_RANGE_VTABLE));
        this
    }
}

rt::forward!(LocationRange as New: new() -> Self = Self::new);

impl CallFrame {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallFrameVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_FRAME_VTABLE));
        self.m_return_value.destroy::<(), (), (), ()>();
        self.m_this.destroy::<(), (), (), ()>();
        self.m_scope_chain.destroy::<(), (), (), ()>();
        self.m_url.destroy();
        self.m_location.destroy::<(), (), (), ()>();
        self.m_function_location.destroy::<(), (), (), ()>();
        self.m_function_name.destroy();
        self.m_call_frame_id.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame_id(&self, value: Ptr<String16>) { self.m_call_frame_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(&self, value: Ptr<String16>) { self.m_function_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_location(&self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(value.p());
        self.m_function_location.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_location(&self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(value.p());
        self.m_location.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) { self.m_url.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_scope_chain(&self, mut value: unique_ptr<VectorScope, default_delete<VectorScope>>) {
        let _value = rt::guard(value.p());
        self.m_scope_chain.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_this(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_this.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_return_value(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_return_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_can_be_restarted(&self, value: bool) {
        self.m().m_can_be_restarted = optional_2::from_value_2(value);
    }
}

impl CallFrameBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(&self, value: Ptr<String16>) -> Ptr<CallFrameBuilder<6>> {
        self.m_result.set_function_name(value);
        self.cast_state::<6>()
    }
}

impl CallFrameBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_location(
        &self,
        mut value: unique_ptr<Location, default_delete<Location>>,
    ) -> Ptr<CallFrameBuilder<14>> {
        let _value = rt::guard(value.p());
        self.m_result.set_location(unique_ptr::new_move(value.p()));
        self.cast_state::<14>()
    }
}

impl CallFrameBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) -> Ptr<CallFrameBuilder<30>> {
        self.m_result.set_url(value);
        self.cast_state::<30>()
    }
}

impl CallFrameBuilder<30> {
    /// Defined below
    #[inline]
    pub unsafe fn set_scope_chain(
        &self,
        mut value: unique_ptr<VectorScope, default_delete<VectorScope>>,
    ) -> Ptr<CallFrameBuilder<62>> {
        let _value = rt::guard(value.p());
        self.m_result.set_scope_chain(unique_ptr::new_move(value.p()));
        self.cast_state::<62>()
    }
}

impl CallFrameBuilder<62> {
    /// Defined below
    #[inline]
    pub unsafe fn set_this(
        &self,
        mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) -> Ptr<CallFrameBuilder<126>> {
        let _value = rt::guard(value.p());
        self.m_result.set_this(unique_ptr::new_move(value.p()));
        self.cast_state::<126>()
    }
}

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(CALL_FRAME_VTABLE));
        self.m().m_call_frame_id = String16::new();
        self.m().m_function_name = String16::new();
        self.m().m_function_location = unique_ptr::<Location, default_delete<Location>>::new();
        self.m().m_location = unique_ptr::<Location, default_delete<Location>>::new();
        self.m().m_url = String16::new();
        self.m().m_scope_chain = unique_ptr::<VectorScope, default_delete<VectorScope>>::new();
        self.m().m_this = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_return_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_can_be_restarted = optional_2::<bool>::new();
    }
}

impl Scope {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ScopeVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SCOPE_VTABLE));
        self.m_empty_reason.destroy();
        self.m_end_location.destroy::<(), (), (), ()>();
        self.m_start_location.destroy::<(), (), (), ()>();
        self.m_name.destroy();
        self.m_object.destroy::<(), (), (), ()>();
        self.m_type.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) { self.m_type.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_object(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_object.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) { self.m_name.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_location(&self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(value.p());
        self.m_start_location.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_end_location(&self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(value.p());
        self.m_end_location.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_empty_reason(&self, value: Ptr<String16>) { self.m_empty_reason.assign_value(value); }
}

impl ScopeBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_object(
        &self,
        mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) -> Ptr<ScopeBuilder<6>> {
        let _value = rt::guard(value.p());
        self.m_result.set_object(unique_ptr::new_move(value.p()));
        self.cast_state::<6>()
    }
}

impl Scope {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(SCOPE_VTABLE));
        self.m().m_type = String16::new();
        self.m().m_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_name = OptionalString16::new();
        self.m().m_start_location = unique_ptr::<Location, default_delete<Location>>::new();
        self.m().m_end_location = unique_ptr::<Location, default_delete<Location>>::new();
        self.m().m_empty_reason = OptionalString16::new();
    }
}

impl SearchMatch {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SearchMatchVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SEARCH_MATCH_VTABLE));
        self.m().base_search_match.vptr = Ptr::new(rt::table!(SEARCH_MATCH_VTABLE, 1));
        self.m_line_content.destroy();
        self.base_search_match.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: f64) { self.m().m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_content(&self, value: Ptr<String16>) { self.m_line_content.assign(value); }
}

impl SearchMatchBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_content(&self, value: Ptr<String16>) -> Ptr<SearchMatchBuilder<6>> {
        self.m_result.set_line_content(value);
        self.cast_state::<6>()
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
        this.vptr = Ptr::new(rt::table!(SEARCH_MATCH_VTABLE));
        this.base_search_match.vptr = Ptr::new(rt::table!(SEARCH_MATCH_VTABLE, 1));
        this.m_line_number = 0.0;
        this
    }
}

rt::forward!(SearchMatch as New: new() -> Self = Self::new);

impl BreakLocation {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BreakLocationVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BREAK_LOCATION_VTABLE));
        self.m_type.destroy();
        self.m_script_id.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) { self.m_script_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) { self.m().m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) { self.m().m_column_number = optional_2::from_value_2(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) { self.m_type.assign_value(value); }
}

impl BreakLocationBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) -> Ptr<BreakLocationBuilder<6>> {
        self.m_result.set_line_number(value);
        self.cast_state::<6>()
    }
}

impl BreakLocation {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(BREAK_LOCATION_VTABLE));
        self.m().m_script_id = String16::new();
        self.m().m_column_number = optional_2::<i32>::new();
        self.m().m_type = OptionalString16::new();
        self.m().m_line_number = 0;
    }
}

impl WasmDisassemblyChunk {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WasmDisassemblyChunkVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_DISASSEMBLY_CHUNK_VTABLE));
        self.m_bytecode_offsets.destroy::<(), (), (), ()>();
        self.m_lines.destroy::<(), (), (), ()>();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_lines(&self, mut value: UniquePtrString16Vector) {
        let _value = rt::guard(value.p());
        self.m_lines.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_bytecode_offsets(&self, mut value: UniquePtrI32VectorDefaultDelete) {
        let _value = rt::guard(value.p());
        self.m_bytecode_offsets.assign_move::<(), (), ()>(value.p());
    }
}

impl WasmDisassemblyChunkBuilder<4> {
    /// Defined below
    #[inline]
    pub unsafe fn set_lines(&self, mut value: UniquePtrString16Vector) -> Ptr<WasmDisassemblyChunkBuilder<6>> {
        let _value = rt::guard(value.p());
        self.m_result.set_lines(UniquePtrString16Vector::new_move(value.p()));
        self.cast_state::<6>()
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
        this.vptr = Ptr::new(rt::table!(WASM_DISASSEMBLY_CHUNK_VTABLE));
        this
    }
}

impl DebugSymbols {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DebugSymbolsVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEBUG_SYMBOLS_VTABLE));
        self.m_external_url.destroy();
        self.m_type.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) { self.m_type.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_external_url(&self, value: Ptr<String16>) { self.m_external_url.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_type: String16::new(),
            m_external_url: OptionalString16::new(),
        };
        this.vptr = Ptr::new(rt::table!(DEBUG_SYMBOLS_VTABLE));
        this
    }
}

impl ResolvedBreakpoint {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ResolvedBreakpointVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RESOLVED_BREAKPOINT_VTABLE));
        self.m_location.destroy::<(), (), (), ()>();
        self.m_breakpoint_id.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_breakpoint_id(&self, value: Ptr<String16>) { self.m_breakpoint_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_location(&self, mut value: unique_ptr<Location, default_delete<Location>>) {
        let _value = rt::guard(value.p());
        self.m_location.assign_move::<(), (), ()>(value.p());
    }
}

impl ResolvedBreakpointBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_location(
        &self,
        mut value: unique_ptr<Location, default_delete<Location>>,
    ) -> Ptr<ResolvedBreakpointBuilder<6>> {
        let _value = rt::guard(value.p());
        self.m_result.set_location(unique_ptr::new_move(value.p()));
        self.cast_state::<6>()
    }
}

impl ResolvedBreakpoint {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_breakpoint_id: String16::new(),
            m_location: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(RESOLVED_BREAKPOINT_VTABLE));
        this
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: Ptr<rt::Table>,
}

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BACKEND_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendVtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub continue_to_location: unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut OptionalString16),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend, optional_2<f64>, *mut String16),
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
        optional_2<f64>,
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
        *mut optional_2<bool>,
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
    type_info: ptr::null(),
    slots: BackendVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub frontend_channel: Ptr<FrontendChannel>,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: Ptr<FrontendChannel>) -> Self { Self { frontend_channel } }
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
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if S_DESC_GUARD.begin() {
            S_DESC
                .start()
                .construct(DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(), rt::len(DESERIALIZER_DESCRIPTOR_FIELDS.p()));
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

rt::forward!(Location as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"columnNumber".as_ptr()), __size: 12 },
        is_optional: true,
        deserializer: Some(LocationDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"lineNumber".as_ptr()), __size: 10 },
        is_optional: false,
        deserializer: Some(LocationDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(LocationDeserializerDescriptorClosure_3::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl LocationDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<Location>().m_column_number.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl LocationDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<Location>().m_line_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl LocationDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<Location>().m_script_id.p())
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Location {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            self.m_script_id.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<11>(Ptr::new(rt::literal(b"lineNumber\0"))),
            self.m_line_number.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<13>(Ptr::new(rt::literal(b"columnNumber\0"))),
            self.m_column_number.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(Location as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl ScriptPosition {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SCRIPT_POSITION_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SCRIPT_POSITION_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ScriptPosition as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SCRIPT_POSITION_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"columnNumber".as_ptr()), __size: 12 },
            is_optional: false,
            deserializer: Some(ScriptPositionDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"lineNumber".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(ScriptPositionDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPositionDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ScriptPositionDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<ScriptPosition>().m_column_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPositionDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ScriptPositionDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<ScriptPosition>().m_line_number.p())
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ScriptPosition {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<11>(Ptr::new(rt::literal(b"lineNumber\0"))),
            self.m_line_number.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<13>(Ptr::new(rt::literal(b"columnNumber\0"))),
            self.m_column_number.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(ScriptPosition as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl LocationRange {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(LocationRange as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"end".as_ptr()), __size: 3 },
            is_optional: false,
            deserializer: Some(LocationRangeDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(LocationRangeDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"start".as_ptr()), __size: 5 },
            is_optional: false,
            deserializer: Some(LocationRangeDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRangeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl LocationRangeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>::deserialize(
            __state,
            __obj.cast::<LocationRange>().m_end.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRangeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl LocationRangeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<LocationRange>().m_script_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRangeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl LocationRangeDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>::deserialize(
            __state,
            __obj.cast::<LocationRange>().m_start.p(),
        )
    }
}

pub static LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static LOCATION_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl LocationRange {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            self.m_script_id.p(),
        );
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"start\0")),
            self.m_start,
            serializer,
            ProtocolTypeTraits<ScriptPosition>
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<ScriptPosition>>(
            make_span::<4>(Ptr::new(rt::literal(b"end\0"))),
            self.m_end,
        );
        serializer.encode_stop();
    }
}

impl CallFrame {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 9]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"callFrameId".as_ptr()), __size: 11 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"canBeRestarted".as_ptr()), __size: 14 },
        is_optional: true,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"functionLocation".as_ptr()), __size: 16 },
        is_optional: true,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"functionName".as_ptr()), __size: 12 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_4::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"location".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_5::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"returnValue".as_ptr()), __size: 11 },
        is_optional: true,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_6::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"scopeChain".as_ptr()), __size: 10 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_7::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"this".as_ptr()), __size: 4 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_8::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"url".as_ptr()), __size: 3 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_9::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CallFrame>().m_call_frame_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<CallFrame>().m_can_be_restarted.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<CallFrame>().m_function_location.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CallFrame>().m_function_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<CallFrame>().m_location.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<CallFrame>().m_return_value.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorScope, default_delete<VectorScope>>>::deserialize(
            __state,
            __obj.cast::<CallFrame>().m_scope_chain.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<CallFrame>().m_this.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CallFrame>().m_url.p())
    }
}

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CallFrame {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"callFrameId\0"))),
            self.m_call_frame_id.p(),
        );
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"functionName\0"))),
            self.m_function_name.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<Location>>(
            make_span::<17>(Ptr::new(rt::literal(b"functionLocation\0"))),
            self.m_function_location,
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<Location>>(
            make_span::<9>(Ptr::new(rt::literal(b"location\0"))),
            self.m_location,
        );
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<4>(Ptr::new(rt::literal(b"url\0"))),
            self.m_url.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorScope>>(
            make_span::<11>(Ptr::new(rt::literal(b"scopeChain\0"))),
            self.m_scope_chain,
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<RemoteObject>>(
            make_span::<5>(Ptr::new(rt::literal(b"this\0"))),
            self.m_this,
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<RemoteObject>>(
            make_span::<12>(Ptr::new(rt::literal(b"returnValue\0"))),
            self.m_return_value,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsBool>(
            make_span::<15>(Ptr::new(rt::literal(b"canBeRestarted\0"))),
            self.m_can_be_restarted.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(CallFrame as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

pub static TYPE_ENUM_GLOBAL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"global".as_ptr()));

pub static TYPE_ENUM_LOCAL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"local".as_ptr()));

pub static TYPE_ENUM_WITH: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"with".as_ptr()));

pub static TYPE_ENUM_CLOSURE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"closure".as_ptr()));

pub static TYPE_ENUM_CATCH: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"catch".as_ptr()));

pub static TYPE_ENUM_BLOCK: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"block".as_ptr()));

pub static TYPE_ENUM_SCRIPT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"script".as_ptr()));

pub static TYPE_ENUM_EVAL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"eval".as_ptr()));

pub static TYPE_ENUM_MODULE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"module".as_ptr()));

pub static WASM_EXPRESSION_STACK: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"wasm-expression-stack".as_ptr()));

pub static NO_VARIABLES: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"no-variables".as_ptr()));

pub static ALL_UNAVAILABLE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"all-unavailable".as_ptr()));

impl Scope {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SCOPE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SCOPE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(Scope as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SCOPE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"emptyReason".as_ptr()), __size: 11 },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"endLocation".as_ptr()), __size: 11 },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"object".as_ptr()), __size: 6 },
        is_optional: false,
        deserializer: Some(ScopeDeserializerDescriptorClosure_4::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"startLocation".as_ptr()), __size: 13 },
        is_optional: true,
        deserializer: Some(ScopeDeserializerDescriptorClosure_5::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"type".as_ptr()), __size: 4 },
        is_optional: false,
        deserializer: Some(ScopeDeserializerDescriptorClosure_6::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(__state, __obj.cast::<Scope>().m_empty_reason.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<Scope>().m_end_location.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(__state, __obj.cast::<Scope>().m_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<Scope>().m_object.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ScopeDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<Scope>().m_start_location.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<Scope>().m_type.p())
    }
}

pub static SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SCOPE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Scope {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"type\0")), self.m_type.p(), serializer);
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<RemoteObject>>(
            make_span::<7>(Ptr::new(rt::literal(b"object\0"))),
            self.m_object,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<5>(Ptr::new(rt::literal(b"name\0"))),
            self.m_name.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<Location>>(
            make_span::<14>(Ptr::new(rt::literal(b"startLocation\0"))),
            self.m_start_location,
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<Location>>(
            make_span::<12>(Ptr::new(rt::literal(b"endLocation\0"))),
            self.m_end_location,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"emptyReason\0"))),
            self.m_empty_reason.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(Scope as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl SearchMatch {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SearchMatch as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"lineContent".as_ptr()), __size: 11 },
        is_optional: false,
        deserializer: Some(SearchMatchDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"lineNumber".as_ptr()), __size: 10 },
        is_optional: false,
        deserializer: Some(SearchMatchDeserializerDescriptorClosure_2::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SearchMatchDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SearchMatch>().m_line_content.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SearchMatchDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, __obj.cast::<SearchMatch>().m_line_number.p())
    }
}

pub static SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SEARCH_MATCH_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SearchMatch {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<11>(Ptr::new(rt::literal(b"lineNumber\0"))),
            self.m_line_number.p(),
        );
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"lineContent\0"))),
            self.m_line_content.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(SearchMatch as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Debugger::SearchMatch {
    pub unsafe fn from_binary(data: Ptr<u8>, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_search_match(Ptr::to(
            &mut rt::scoped(DeserializableProtocolObject::<SearchMatch>::from_binary(data, length)).0,
        ))
    }
}

pub static DEBUGGER_STATEMENT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"debuggerStatement".as_ptr()));

pub static TYPE_ENUM_CALL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"call".as_ptr()));

pub static TYPE_ENUM_RETURN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"return".as_ptr()));

impl BreakLocation {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"columnNumber".as_ptr()), __size: 12 },
            is_optional: true,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"lineNumber".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"type".as_ptr()), __size: 4 },
            is_optional: true,
            deserializer: Some(BreakLocationDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<BreakLocation>().m_column_number.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<BreakLocation>().m_line_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<BreakLocation>().m_script_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocationDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl BreakLocationDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(__state, __obj.cast::<BreakLocation>().m_type.p())
    }
}

pub static BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static BREAK_LOCATION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BreakLocation {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            self.m_script_id.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<11>(Ptr::new(rt::literal(b"lineNumber\0"))),
            self.m_line_number.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<13>(Ptr::new(rt::literal(b"columnNumber\0"))),
            self.m_column_number.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<5>(Ptr::new(rt::literal(b"type\0"))),
            self.m_type.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(BreakLocation as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl WasmDisassemblyChunk {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"bytecodeOffsets".as_ptr()), __size: 15 },
            is_optional: false,
            deserializer: Some(WasmDisassemblyChunkDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"lines".as_ptr()), __size: 5 },
            is_optional: false,
            deserializer: Some(WasmDisassemblyChunkDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunkDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl WasmDisassemblyChunkDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrI32VectorDefaultDelete>::deserialize(
            __state,
            __obj.cast::<WasmDisassemblyChunk>().m_bytecode_offsets.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrString16Vector>::deserialize(
            __state,
            __obj.cast::<WasmDisassemblyChunk>().m_lines.p(),
        )
    }
}

pub static WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static WASM_DISASSEMBLY_CHUNK_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmDisassemblyChunk {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"lines\0")),
            self.m_lines,
            serializer,
            ProtocolTypeTraitsVector<vector<String16, allocator<String16>>>
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>>(
            make_span::<16>(Ptr::new(rt::literal(b"bytecodeOffsets\0"))),
            self.m_bytecode_offsets,
        );
        serializer.encode_stop();
    }
}

rt::forward!(WasmDisassemblyChunk as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

pub static JAVA_SCRIPT: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"JavaScript"));

pub static WEB_ASSEMBLY: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"WebAssembly"));

pub static SOURCE_MAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"SourceMap".as_ptr()));

pub static EMBEDDED_DWARF: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"EmbeddedDWARF".as_ptr()));

pub static EXTERNAL_DWARF: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"ExternalDWARF".as_ptr()));

impl DebugSymbols {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"externalURL".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(DebugSymbolsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"type".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(DebugSymbolsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbolsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DebugSymbolsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<DebugSymbols>().m_external_url.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbolsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl DebugSymbolsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<DebugSymbols>().m_type.p())
    }
}

pub static DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DEBUG_SYMBOLS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DebugSymbols {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"type\0")), self.m_type.p(), serializer);
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"externalURL\0"))),
            self.m_external_url.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(DebugSymbols as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl ResolvedBreakpoint {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"breakpointId".as_ptr()), __size: 12 },
            is_optional: false,
            deserializer: Some(ResolvedBreakpointDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"location".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(ResolvedBreakpointDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpointDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ResolvedBreakpointDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ResolvedBreakpoint>().m_breakpoint_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpointDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ResolvedBreakpointDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<ResolvedBreakpoint>().m_location.p(),
        )
    }
}

pub static RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RESOLVED_BREAKPOINT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ResolvedBreakpoint {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"breakpointId\0"))),
            self.m_breakpoint_id.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<Location>>(
            make_span::<9>(Ptr::new(rt::literal(b"location\0"))),
            self.m_location,
        );
        serializer.encode_stop();
    }
}

rt::forward!(ResolvedBreakpoint as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

// ------------- Enum values from params.

pub static ANY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"any".as_ptr()));

pub static CURRENT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"current".as_ptr()));

pub static STEP_INTO: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"StepInto".as_ptr()));

pub static BEFORE_SCRIPT_EXECUTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"beforeScriptExecution".as_ptr()));

pub static BEFORE_SCRIPT_WITH_SOURCE_MAP_EXECUTION: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"beforeScriptWithSourceMapExecution".as_ptr()));

pub static NONE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"none".as_ptr()));

pub static CAUGHT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"caught".as_ptr()));

pub static UNCAUGHT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"uncaught".as_ptr()));

pub static ALL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"all".as_ptr()));

pub static OK: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"Ok".as_ptr()));

pub static COMPILE_ERROR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"CompileError".as_ptr()));

pub static BLOCKED_BY_ACTIVE_GENERATOR: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"BlockedByActiveGenerator".as_ptr()));

pub static BLOCKED_BY_ACTIVE_FUNCTION: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"BlockedByActiveFunction".as_ptr()));

pub static BLOCKED_BY_TOP_LEVEL_ES_MODULE_CHANGE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"BlockedByTopLevelEsModuleChange".as_ptr()));

pub static AMBIGUOUS: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"ambiguous".as_ptr()));

pub static ASSERT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"assert".as_ptr()));

pub static CSP_VIOLATION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"CSPViolation".as_ptr()));

pub static DEBUG_COMMAND: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"debugCommand".as_ptr()));

pub static DOM: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"DOM".as_ptr()));

pub static EVENT_LISTENER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"EventListener".as_ptr()));

pub static EXCEPTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"exception".as_ptr()));

pub static INSTRUMENTATION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"instrumentation".as_ptr()));

pub static OOM: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"OOM".as_ptr()));

pub static OTHER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"other".as_ptr()));

pub static PROMISE_REJECTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"promiseRejection".as_ptr()));

pub static XHR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"XHR".as_ptr()));

pub static STEP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"step".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static AMBIGUOUS_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"ambiguous".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static ASSERT_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"assert".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static CSP_VIOLATION_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"CSPViolation".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static DEBUG_COMMAND_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"debugCommand".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static DOM_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"DOM".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static EVENT_LISTENER_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"EventListener".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static EXCEPTION_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"exception".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static INSTRUMENTATION_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"instrumentation".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static OOM_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"OOM".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static OTHER_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"other".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static PROMISE_REJECTION_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"promiseRejection".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static XHR_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"XHR".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
pub static STEP_2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"step".as_ptr()));

impl Frontend {
    // ------------- Frontend notifications.

    pub unsafe fn breakpoint_resolved(
        &self,
        breakpoint_id: Ptr<String16>,
        mut location: unique_ptr<Location, default_delete<Location>>,
    ) {
        let _location = rt::guard(location.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"breakpointId\0"))),
            breakpoint_id,
        );
        serializer.add_field::<_, _, ProtocolTypeTraits<Location>>(
            make_span::<9>(Ptr::new(rt::literal(b"location\0"))),
            location,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Debugger.breakpointResolved".p(), serializer.finish()));
    }

    pub unsafe fn paused(
        &self,
        mut call_frames: unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>,
        reason: Ptr<String16>,
        mut data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        mut hit_breakpoints: UniquePtrString16Vector,
        mut async_stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        mut async_stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
        mut async_call_stack_trace_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
    ) {
        let _call_frames = rt::guard(call_frames.p());
        let _data = rt::guard(data.p());
        let _hit_breakpoints = rt::guard(hit_breakpoints.p());
        let _async_stack_trace = rt::guard(async_stack_trace.p());
        let _async_stack_trace_id = rt::guard(async_stack_trace_id.p());
        let _async_call_stack_trace_id = rt::guard(async_call_stack_trace_id.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorCallFrame>>(
            make_span::<11>(Ptr::new(rt::literal(b"callFrames\0"))),
            call_frames,
        );
        serializer
            .add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<7>(Ptr::new(rt::literal(b"reason\0"))), reason);
        serializer.add_field_dictionary_value(make_span::<5>(Ptr::new(rt::literal(b"data\0"))), data);
        serializer.add_field::<_, _, ProtocolTypeTraitsVector<vector<String16, allocator<String16>>>>(
            make_span::<15>(Ptr::new(rt::literal(b"hitBreakpoints\0"))),
            hit_breakpoints,
        );
        serializer.add_field::<_, _, ProtocolTypeTraits<StackTrace>>(
            make_span::<16>(Ptr::new(rt::literal(b"asyncStackTrace\0"))),
            async_stack_trace,
        );
        serializer.add_field::<_, _, ProtocolTypeTraits<StackTraceId>>(
            make_span::<18>(Ptr::new(rt::literal(b"asyncStackTraceId\0"))),
            async_stack_trace_id,
        );
        serializer.add_field::<_, _, ProtocolTypeTraits<StackTraceId>>(
            make_span::<22>(Ptr::new(rt::literal(b"asyncCallStackTraceId\0"))),
            async_call_stack_trace_id,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Debugger.paused".p(), serializer.finish()));
    }

    pub unsafe fn resumed(&self) {
        if self.frontend_channel.is_null() {
            return;
        }
        self.frontend_channel.send_protocol_notification(create_notification(
            c"Debugger.resumed".p(),
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        ));
    }

    pub unsafe fn script_failed_to_parse(
        &self,
        script_id: Ptr<String16>,
        url: Ptr<String16>,
        start_line: i32,
        start_column: i32,
        end_line: i32,
        end_column: i32,
        execution_context_id: i32,
        hash: Ptr<String16>,
        build_id: Ptr<String16>,
        mut execution_context_aux_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        source_map_url: Ptr<OptionalString16>,
        has_source_url: optional_2<bool>,
        is_module: optional_2<bool>,
        length: optional_2<i32>,
        mut stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        code_offset: optional_2<i32>,
        script_language: Ptr<OptionalString16>,
        embedder_name: Ptr<OptionalString16>,
    ) {
        let _execution_context_aux_data = rt::guard(execution_context_aux_data.p());
        let _stack_trace = rt::guard(stack_trace.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            script_id,
        );
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<4>(Ptr::new(rt::literal(b"url\0"))), url);
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<10>(Ptr::new(rt::literal(b"startLine\0"))),
            start_line.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<12>(Ptr::new(rt::literal(b"startColumn\0"))),
            start_column.p(),
        );
        serializer
            .add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<8>(Ptr::new(rt::literal(b"endLine\0"))), end_line.p());
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<10>(Ptr::new(rt::literal(b"endColumn\0"))),
            end_column.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<19>(Ptr::new(rt::literal(b"executionContextId\0"))),
            execution_context_id.p(),
        );
        serializer
            .add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<5>(Ptr::new(rt::literal(b"hash\0"))), hash);
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"buildId\0"))),
            build_id,
        );
        serializer.add_field_dictionary_value(
            make_span::<24>(Ptr::new(rt::literal(b"executionContextAuxData\0"))),
            execution_context_aux_data,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"sourceMapURL\0"))),
            source_map_url,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsBool>(
            make_span::<13>(Ptr::new(rt::literal(b"hasSourceURL\0"))),
            has_source_url.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsBool>(
            make_span::<9>(Ptr::new(rt::literal(b"isModule\0"))),
            is_module.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsI32>(
            make_span::<7>(Ptr::new(rt::literal(b"length\0"))),
            length.p(),
        );
        serializer.add_field::<_, _, ProtocolTypeTraits<StackTrace>>(
            make_span::<11>(Ptr::new(rt::literal(b"stackTrace\0"))),
            stack_trace,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsI32>(
            make_span::<11>(Ptr::new(rt::literal(b"codeOffset\0"))),
            code_offset.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<15>(Ptr::new(rt::literal(b"scriptLanguage\0"))),
            script_language,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"embedderName\0"))),
            embedder_name,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Debugger.scriptFailedToParse".p(), serializer.finish()));
    }

    pub unsafe fn script_parsed(
        &self,
        script_id: Ptr<String16>,
        url: Ptr<String16>,
        start_line: i32,
        start_column: i32,
        end_line: i32,
        end_column: i32,
        execution_context_id: i32,
        hash: Ptr<String16>,
        build_id: Ptr<String16>,
        mut execution_context_aux_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        is_live_edit: optional_2<bool>,
        source_map_url: Ptr<OptionalString16>,
        has_source_url: optional_2<bool>,
        is_module: optional_2<bool>,
        length: optional_2<i32>,
        mut stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        code_offset: optional_2<i32>,
        script_language: Ptr<OptionalString16>,
        mut debug_symbols: unique_ptr<VectorDebugSymbols, default_delete<VectorDebugSymbols>>,
        embedder_name: Ptr<OptionalString16>,
        mut resolved_breakpoints: unique_ptr<VectorResolvedBreakpoint, default_delete<VectorResolvedBreakpoint>>,
    ) {
        let _execution_context_aux_data = rt::guard(execution_context_aux_data.p());
        let _stack_trace = rt::guard(stack_trace.p());
        let _debug_symbols = rt::guard(debug_symbols.p());
        let _resolved_breakpoints = rt::guard(resolved_breakpoints.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            script_id,
        );
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<4>(Ptr::new(rt::literal(b"url\0"))), url);
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<10>(Ptr::new(rt::literal(b"startLine\0"))),
            start_line.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<12>(Ptr::new(rt::literal(b"startColumn\0"))),
            start_column.p(),
        );
        serializer
            .add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<8>(Ptr::new(rt::literal(b"endLine\0"))), end_line.p());
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<10>(Ptr::new(rt::literal(b"endColumn\0"))),
            end_column.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<19>(Ptr::new(rt::literal(b"executionContextId\0"))),
            execution_context_id.p(),
        );
        serializer
            .add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<5>(Ptr::new(rt::literal(b"hash\0"))), hash);
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"buildId\0"))),
            build_id,
        );
        serializer.add_field_dictionary_value(
            make_span::<24>(Ptr::new(rt::literal(b"executionContextAuxData\0"))),
            execution_context_aux_data,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsBool>(
            make_span::<11>(Ptr::new(rt::literal(b"isLiveEdit\0"))),
            is_live_edit.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"sourceMapURL\0"))),
            source_map_url,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsBool>(
            make_span::<13>(Ptr::new(rt::literal(b"hasSourceURL\0"))),
            has_source_url.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsBool>(
            make_span::<9>(Ptr::new(rt::literal(b"isModule\0"))),
            is_module.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsI32>(
            make_span::<7>(Ptr::new(rt::literal(b"length\0"))),
            length.p(),
        );
        serializer.add_field::<_, _, ProtocolTypeTraits<StackTrace>>(
            make_span::<11>(Ptr::new(rt::literal(b"stackTrace\0"))),
            stack_trace,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsI32>(
            make_span::<11>(Ptr::new(rt::literal(b"codeOffset\0"))),
            code_offset.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<15>(Ptr::new(rt::literal(b"scriptLanguage\0"))),
            script_language,
        );
        serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorDebugSymbols>>(
            make_span::<13>(Ptr::new(rt::literal(b"debugSymbols\0"))),
            debug_symbols,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"embedderName\0"))),
            embedder_name,
        );
        serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorResolvedBreakpoint>>(
            make_span::<20>(Ptr::new(rt::literal(b"resolvedBreakpoints\0"))),
            resolved_breakpoints,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Debugger.scriptParsed".p(), serializer.finish()));
    }

    pub unsafe fn flush(&self) { self.frontend_channel.flush_protocol_notifications(); }

    pub unsafe fn send_raw_notification(
        &self,
        mut notification: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _notification = rt::guard(notification.p());
        self.frontend_channel.send_protocol_notification(unique_ptr::new_move(notification.p()));
    }
}

// --------------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl {
    pub base: DomainDispatcher,
    pub m_backend: Ptr<Backend>,
}

rt::derives!(DomainDispatcherImpl, base: DomainDispatcher);

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn construct(&self, frontend_channel: Ptr<FrontendChannel>, backend: Ptr<Backend>) {
        DomainDispatcher::construct(self, frontend_channel);
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_DISPATCHER_IMPL_VTABLE));
        self.m().m_backend = backend;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DomainDispatcherImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DomainDispatcher::destroy(self); }

    pub unsafe fn continue_to_location_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).continue_to_location(Ptr::new(p1))
    }

    pub unsafe fn disable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).disable(Ptr::new(p1)) }

    pub unsafe fn enable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).enable(Ptr::new(p1)) }

    pub unsafe fn evaluate_on_call_frame_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).evaluate_on_call_frame(Ptr::new(p1))
    }

    pub unsafe fn get_possible_breakpoints_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_possible_breakpoints(Ptr::new(p1))
    }

    pub unsafe fn get_script_source_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_script_source(Ptr::new(p1))
    }

    pub unsafe fn disassemble_wasm_module_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).disassemble_wasm_module(Ptr::new(p1))
    }

    pub unsafe fn next_wasm_disassembly_chunk_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).next_wasm_disassembly_chunk(Ptr::new(p1))
    }

    pub unsafe fn get_wasm_bytecode_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_wasm_bytecode(Ptr::new(p1))
    }

    pub unsafe fn get_stack_trace_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).get_stack_trace(Ptr::new(p1)) }

    pub unsafe fn pause_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).pause(Ptr::new(p1)) }

    pub unsafe fn pause_on_async_call_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).pause_on_async_call(Ptr::new(p1))
    }

    pub unsafe fn remove_breakpoint_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).remove_breakpoint(Ptr::new(p1))
    }

    pub unsafe fn restart_frame_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).restart_frame(Ptr::new(p1)) }

    pub unsafe fn resume_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).resume(Ptr::new(p1)) }

    pub unsafe fn search_in_content_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).search_in_content(Ptr::new(p1))
    }

    pub unsafe fn set_async_call_stack_depth_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_async_call_stack_depth(Ptr::new(p1))
    }

    pub unsafe fn set_blackbox_execution_contexts_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_blackbox_execution_contexts(Ptr::new(p1))
    }

    pub unsafe fn set_blackbox_patterns_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_blackbox_patterns(Ptr::new(p1))
    }

    pub unsafe fn set_blackboxed_ranges_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_blackboxed_ranges(Ptr::new(p1))
    }

    pub unsafe fn set_breakpoint_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).set_breakpoint(Ptr::new(p1)) }

    pub unsafe fn set_instrumentation_breakpoint_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_instrumentation_breakpoint(Ptr::new(p1))
    }

    pub unsafe fn set_breakpoint_by_url_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_breakpoint_by_url(Ptr::new(p1))
    }

    pub unsafe fn set_breakpoint_on_function_call_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_breakpoint_on_function_call(Ptr::new(p1))
    }

    pub unsafe fn set_breakpoints_active_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_breakpoints_active(Ptr::new(p1))
    }

    pub unsafe fn set_pause_on_exceptions_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_pause_on_exceptions(Ptr::new(p1))
    }

    pub unsafe fn set_return_value_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).set_return_value(Ptr::new(p1)) }

    pub unsafe fn set_script_source_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_script_source(Ptr::new(p1))
    }

    pub unsafe fn set_skip_all_pauses_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_skip_all_pauses(Ptr::new(p1))
    }

    pub unsafe fn set_variable_value_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_variable_value(Ptr::new(p1))
    }

    pub unsafe fn step_into_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).step_into(Ptr::new(p1)) }

    pub unsafe fn step_out_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).step_out(Ptr::new(p1)) }

    pub unsafe fn step_over_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).step_over(Ptr::new(p1)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImplVtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub dispatch: unsafe fn(*mut DomainDispatcherImpl, span<u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DomainDispatcherImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            dispatch: |p0, p1, p2| unsafe { (*p0).dispatch(p1, Ptr::new(p2)) },
        },
    },));

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        let commands = rt::new_at(
            rt::operator_new(size_of::<VectorU8PairMember>()).cast::<VectorU8PairMember>(),
            VectorU8PairMember::from_initializer_list_initializer_list(initializer_list::of(&[
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"continueToLocation".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::continue_to_location_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disassembleWasmModule".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::disassemble_wasm_module_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"evaluateOnCallFrame".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::evaluate_on_call_frame_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getPossibleBreakpoints".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_possible_breakpoints_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getScriptSource".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_script_source_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getStackTrace".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_stack_trace_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getWasmBytecode".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_wasm_bytecode_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"nextWasmDisassemblyChunk".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::next_wasm_disassembly_chunk_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"pause".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::pause_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"pauseOnAsyncCall".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::pause_on_async_call_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"removeBreakpoint".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::remove_breakpoint_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"restartFrame".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::restart_frame_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"resume".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::resume_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"searchInContent".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::search_in_content_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setAsyncCallStackDepth".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_async_call_stack_depth_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBlackboxExecutionContexts".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_blackbox_execution_contexts_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBlackboxPatterns".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_blackbox_patterns_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBlackboxedRanges".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_blackboxed_ranges_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpoint".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoint_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpointByUrl".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoint_by_url_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpointOnFunctionCall".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoint_on_function_call_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setBreakpointsActive".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_breakpoints_active_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setInstrumentationBreakpoint".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_instrumentation_breakpoint_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setPauseOnExceptions".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_pause_on_exceptions_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setReturnValue".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_return_value_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setScriptSource".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_script_source_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setSkipAllPauses".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_skip_all_pauses_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setVariableValue".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_variable_value_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stepInto".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::step_into_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stepOut".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::step_out_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stepOver".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::step_over_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
            ])),
        );
        *COMMAND_BY_NAME_COMMANDS.p().m() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value::<rt::MemberFn>(
        *COMMAND_BY_NAME_COMMANDS.p(),
        command_name,
        rt::zeroed!(rt::MemberFn),
    )
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<Ptr<VectorU8PairMember>> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(&self, command_name: span<u8>, dispatchable: Ptr<Dispatchable>) -> bool {
        let handler = command_by_name(command_name);
        if handler.is_none() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(self.p())(
            handler.adjust(self.p()).raw(),
            dispatchable.raw(),
        );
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
    pub unsafe fn new() -> Self { Self { location: unique_ptr::new(), target_call_frames: OptionalString16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.target_call_frames.destroy();
        self.location.destroy::<(), (), (), ()>();
    }
}

impl rt::Destroy for ContinueToLocationParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContinueToLocationParams) { ContinueToLocationParams::destroy(&*this) }
}

impl ContinueToLocationParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ContinueToLocationParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"location".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(ContinueToLocationParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"targetCallFrames".as_ptr()), __size: 16 },
            is_optional: true,
            deserializer: Some(ContinueToLocationParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueToLocationParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ContinueToLocationParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<ContinueToLocationParams>().location.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<ContinueToLocationParams>().target_call_frames.p(),
        )
    }
}

pub static CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static CONTINUE_TO_LOCATION_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn continue_to_location(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(ContinueToLocationParams, params = ContinueToLocationParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            let a = unique_ptr::new_move(params.location.p());
            rt::object!(t = OptionalString16::construct_move(params.target_call_frames.p()));
            m_backend.cast::<V8DebuggerAgentImpl>().continue_to_location(response, a, t);
        }
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }

    pub unsafe fn disable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().disable(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableParams {
    pub max_scripts_cache_size: optional_2<f64>,
}

impl EnableParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { max_scripts_cache_size: optional_2::new() } }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EnableParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"maxScriptsCacheSize".as_ptr()), __size: 19 },
        is_optional: true,
        deserializer: Some(EnableParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EnableParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<f64>>::deserialize(
            __state,
            __obj.cast::<EnableParams>().max_scripts_cache_size.p(),
        )
    }
}

pub static ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ENABLE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn enable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = EnableParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_debugger_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().enable(
            response,
            params.max_scripts_cache_size,
            out_debugger_id.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<11>(Ptr::new(rt::literal(b"debuggerId\0"))),
                    out_debugger_id.p(),
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParams {
    pub call_frame_id: String16,
    pub expression: String16,
    pub object_group: OptionalString16,
    pub include_command_line_api: optional_2<bool>,
    pub silent: optional_2<bool>,
    pub return_by_value: optional_2<bool>,
    pub generate_preview: optional_2<bool>,
    pub throw_on_side_effect: optional_2<bool>,
    pub timeout: optional_2<f64>,
    pub scope_number: optional_2<i32>,
}

impl EvaluateOnCallFrameParams {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().call_frame_id = String16::new();
        self.m().expression = String16::new();
        self.m().object_group = OptionalString16::new();
        self.m().include_command_line_api = optional_2::<bool>::new();
        self.m().silent = optional_2::<bool>::new();
        self.m().return_by_value = optional_2::<bool>::new();
        self.m().generate_preview = optional_2::<bool>::new();
        self.m().throw_on_side_effect = optional_2::<bool>::new();
        self.m().timeout = optional_2::<f64>::new();
        self.m().scope_number = optional_2::<i32>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.object_group.destroy();
        self.expression.destroy();
        self.call_frame_id.destroy();
    }
}

impl rt::Destroy for EvaluateOnCallFrameParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut EvaluateOnCallFrameParams) { EvaluateOnCallFrameParams::destroy(&*this) }
}

impl EvaluateOnCallFrameParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EvaluateOnCallFrameParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 10]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"callFrameId".as_ptr()), __size: 11 },
            is_optional: false,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"expression".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"generatePreview".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"includeCommandLineAPI".as_ptr()), __size: 21 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectGroup".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"returnByValue".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_6::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scopeNumber".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_7::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"silent".as_ptr()), __size: 6 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_8::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"throwOnSideEffect".as_ptr()), __size: 17 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_9::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"timeout".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(EvaluateOnCallFrameParamsDeserializerDescriptorClosure_10::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<EvaluateOnCallFrameParams>().call_frame_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<EvaluateOnCallFrameParams>().expression.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateOnCallFrameParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl EvaluateOnCallFrameParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().generate_preview.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().include_command_line_api.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().object_group.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().return_by_value.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().scope_number.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().silent.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().throw_on_side_effect.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<f64>>::deserialize(
            __state,
            __obj.cast::<EvaluateOnCallFrameParams>().timeout.p(),
        )
    }
}

pub static EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static EVALUATE_ON_CALL_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn evaluate_on_call_frame(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = EvaluateOnCallFrameParams::construct());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, out_result = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            rt::object!(t = OptionalString16::construct_move(params.object_group.p()));
            m_backend.cast::<V8DebuggerAgentImpl>().evaluate_on_call_frame(
                response,
                params.call_frame_id.p(),
                params.expression.p(),
                t,
                params.include_command_line_api,
                params.silent,
                params.return_by_value,
                params.generate_preview,
                params.throw_on_side_effect,
                params.timeout,
                params.scope_number,
                out_result.p(),
                out_exception_details.p(),
            );
        }
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraits<RemoteObject>>(
                    make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
                    out_result,
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<ExceptionDetails>>(
                    make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
                    out_exception_details,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPossibleBreakpointsParams {
    pub start: unique_ptr<Location, default_delete<Location>>,
    pub end: unique_ptr<Location, default_delete<Location>>,
    pub restrict_to_function: optional_2<bool>,
}

impl GetPossibleBreakpointsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { start: unique_ptr::new(), end: unique_ptr::new(), restrict_to_function: optional_2::new() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.end.destroy::<(), (), (), ()>();
        self.start.destroy::<(), (), (), ()>();
    }
}

impl rt::Destroy for GetPossibleBreakpointsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPossibleBreakpointsParams) { GetPossibleBreakpointsParams::destroy(&*this) }
}

impl GetPossibleBreakpointsParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetPossibleBreakpointsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"end".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(GetPossibleBreakpointsParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"restrictToFunction".as_ptr()), __size: 18 },
            is_optional: true,
            deserializer: Some(GetPossibleBreakpointsParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"start".as_ptr()), __size: 5 },
            is_optional: false,
            deserializer: Some(GetPossibleBreakpointsParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPossibleBreakpointsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetPossibleBreakpointsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<GetPossibleBreakpointsParams>().end.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<GetPossibleBreakpointsParams>().restrict_to_function.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<GetPossibleBreakpointsParams>().start.p(),
        )
    }
}

pub static GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_POSSIBLE_BREAKPOINTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_possible_breakpoints(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetPossibleBreakpointsParams, params = GetPossibleBreakpointsParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorBreakLocation, default_delete<VectorBreakLocation>>, out_locations = unique_ptr::<VectorBreakLocation, default_delete<VectorBreakLocation>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().get_possible_breakpoints(
            response,
            unique_ptr::new_move(params.start.p()),
            unique_ptr::new_move(params.end.p()),
            params.restrict_to_function,
            out_locations.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorBreakLocation>>(
                    make_span::<10>(Ptr::new(rt::literal(b"locations\0"))),
                    out_locations,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub unsafe fn destroy(&self) { self.script_id.destroy(); }
}

impl rt::Destroy for GetScriptSourceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetScriptSourceParams) { GetScriptSourceParams::destroy(&*this) }
}

impl GetScriptSourceParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetScriptSourceParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(GetScriptSourceParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetScriptSourceParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetScriptSourceParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<GetScriptSourceParams>().script_id.p())
    }
}

pub static GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_script_source(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetScriptSourceParams, params = GetScriptSourceParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_script_source = String16::new());
        rt::scoped!(OptionalBinary, out_bytecode = OptionalBinary::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().get_script_source(
            response,
            params.script_id.p(),
            out_script_source.p(),
            out_bytecode.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<13>(Ptr::new(rt::literal(b"scriptSource\0"))),
                    out_script_source.p(),
                );
                serializer.add_field_optional_2::<_, ProtocolTypeTraitsBinary>(
                    make_span::<9>(Ptr::new(rt::literal(b"bytecode\0"))),
                    out_bytecode.p(),
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub unsafe fn destroy(&self) { self.script_id.destroy(); }
}

impl rt::Destroy for DisassembleWasmModuleParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisassembleWasmModuleParams) { DisassembleWasmModuleParams::destroy(&*this) }
}

impl DisassembleWasmModuleParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(DisassembleWasmModuleParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(DisassembleWasmModuleParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassembleWasmModuleParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DisassembleWasmModuleParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<DisassembleWasmModuleParams>().script_id.p())
    }
}

pub static DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static DISASSEMBLE_WASM_MODULE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn disassemble_wasm_module(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(DisassembleWasmModuleParams, params = DisassembleWasmModuleParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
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
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().disassemble_wasm_module(
            response,
            params.script_id.p(),
            out_stream_id.p(),
            out_total_number_of_lines.p(),
            out_function_body_offsets.p(),
            out_chunk.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
                    make_span::<9>(Ptr::new(rt::literal(b"streamId\0"))),
                    out_stream_id.p(),
                );
                serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
                    make_span::<19>(Ptr::new(rt::literal(b"totalNumberOfLines\0"))),
                    out_total_number_of_lines.p(),
                );
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>>(
                    make_span::<20>(Ptr::new(rt::literal(b"functionBodyOffsets\0"))),
                    out_function_body_offsets,
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<WasmDisassemblyChunk>>(
                    make_span::<6>(Ptr::new(rt::literal(b"chunk\0"))),
                    out_chunk,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub unsafe fn destroy(&self) { self.stream_id.destroy(); }
}

impl rt::Destroy for NextWasmDisassemblyChunkParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut NextWasmDisassemblyChunkParams) { NextWasmDisassemblyChunkParams::destroy(&*this) }
}

impl NextWasmDisassemblyChunkParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(NextWasmDisassemblyChunkParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"streamId".as_ptr()), __size: 8 },
    is_optional: false,
    deserializer: Some(NextWasmDisassemblyChunkParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextWasmDisassemblyChunkParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl NextWasmDisassemblyChunkParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<NextWasmDisassemblyChunkParams>().stream_id.p())
    }
}

pub static NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static NEXT_WASM_DISASSEMBLY_CHUNK_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn next_wasm_disassembly_chunk(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(NextWasmDisassemblyChunkParams, params = NextWasmDisassemblyChunkParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>, out_chunk = unique_ptr::<WasmDisassemblyChunk, default_delete<WasmDisassemblyChunk>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().next_wasm_disassembly_chunk(
            response,
            params.stream_id.p(),
            out_chunk.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraits<WasmDisassemblyChunk>>(
                    make_span::<6>(Ptr::new(rt::literal(b"chunk\0"))),
                    out_chunk,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub unsafe fn destroy(&self) { self.script_id.destroy(); }
}

impl rt::Destroy for GetWasmBytecodeParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetWasmBytecodeParams) { GetWasmBytecodeParams::destroy(&*this) }
}

impl GetWasmBytecodeParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetWasmBytecodeParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(GetWasmBytecodeParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetWasmBytecodeParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetWasmBytecodeParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<GetWasmBytecodeParams>().script_id.p())
    }
}

pub static GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_WASM_BYTECODE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_wasm_bytecode(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetWasmBytecodeParams, params = GetWasmBytecodeParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(Binary, out_bytecode = Binary::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().get_wasm_bytecode(
            response,
            params.script_id.p(),
            out_bytecode.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsBinary>(
                    make_span::<9>(Ptr::new(rt::literal(b"bytecode\0"))),
                    out_bytecode.p(),
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub unsafe fn new() -> Self { Self { stack_trace_id: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.stack_trace_id.destroy::<(), (), (), ()>(); }
}

impl rt::Destroy for GetStackTraceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetStackTraceParams) { GetStackTraceParams::destroy(&*this) }
}

impl GetStackTraceParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetStackTraceParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"stackTraceId".as_ptr()), __size: 12 },
        is_optional: false,
        deserializer: Some(GetStackTraceParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetStackTraceParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetStackTraceParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTraceId, default_delete<StackTraceId>>>::deserialize(
            __state,
            __obj.cast::<GetStackTraceParams>().stack_trace_id.p(),
        )
    }
}

pub static GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static GET_STACK_TRACE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_stack_trace(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetStackTraceParams, params = GetStackTraceParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, out_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().get_stack_trace(
            response,
            unique_ptr::new_move(params.stack_trace_id.p()),
            out_stack_trace.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraits<StackTrace>>(
                    make_span::<11>(Ptr::new(rt::literal(b"stackTrace\0"))),
                    out_stack_trace,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }

    pub unsafe fn pause(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().pause(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn new() -> Self { Self { parent_stack_trace_id: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.parent_stack_trace_id.destroy::<(), (), (), ()>(); }
}

impl rt::Destroy for PauseOnAsyncCallParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseOnAsyncCallParams) { PauseOnAsyncCallParams::destroy(&*this) }
}

impl PauseOnAsyncCallParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(PauseOnAsyncCallParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"parentStackTraceId".as_ptr()), __size: 18 },
        is_optional: false,
        deserializer: Some(PauseOnAsyncCallParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseOnAsyncCallParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PauseOnAsyncCallParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTraceId, default_delete<StackTraceId>>>::deserialize(
            __state,
            __obj.cast::<PauseOnAsyncCallParams>().parent_stack_trace_id.p(),
        )
    }
}

pub static PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static PAUSE_ON_ASYNC_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn pause_on_async_call(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(PauseOnAsyncCallParams, params = PauseOnAsyncCallParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend
            .cast::<V8DebuggerAgentImpl>()
            .pause_on_async_call(response, unique_ptr::new_move(params.parent_stack_trace_id.p()));
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn destroy(&self) { self.breakpoint_id.destroy(); }
}

impl rt::Destroy for RemoveBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemoveBreakpointParams) { RemoveBreakpointParams::destroy(&*this) }
}

impl RemoveBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RemoveBreakpointParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"breakpointId".as_ptr()), __size: 12 },
        is_optional: false,
        deserializer: Some(RemoveBreakpointParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveBreakpointParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RemoveBreakpointParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<RemoveBreakpointParams>().breakpoint_id.p())
    }
}

pub static REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static REMOVE_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn remove_breakpoint(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RemoveBreakpointParams, params = RemoveBreakpointParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().remove_breakpoint(response, params.breakpoint_id.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn destroy(&self) {
        self.mode.destroy();
        self.call_frame_id.destroy();
    }
}

impl rt::Destroy for RestartFrameParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RestartFrameParams) { RestartFrameParams::destroy(&*this) }
}

impl RestartFrameParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RestartFrameParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"callFrameId".as_ptr()), __size: 11 },
            is_optional: false,
            deserializer: Some(RestartFrameParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"mode".as_ptr()), __size: 4 },
            is_optional: true,
            deserializer: Some(RestartFrameParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestartFrameParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RestartFrameParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<RestartFrameParams>().call_frame_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestartFrameParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl RestartFrameParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<RestartFrameParams>().mode.p(),
        )
    }
}

pub static RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RESTART_FRAME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn restart_frame(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RestartFrameParams, params = RestartFrameParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>, out_call_frames = unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::new());
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, out_async_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new());
        rt::scoped!(unique_ptr<StackTraceId, default_delete<StackTraceId>>, out_async_stack_trace_id = unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            rt::object!(t = OptionalString16::construct_move(params.mode.p()));
            m_backend.cast::<V8DebuggerAgentImpl>().restart_frame(
                response,
                params.call_frame_id.p(),
                t,
                out_call_frames.p(),
                out_async_stack_trace.p(),
                out_async_stack_trace_id.p(),
            );
        }
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorCallFrame>>(
                    make_span::<11>(Ptr::new(rt::literal(b"callFrames\0"))),
                    out_call_frames,
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<StackTrace>>(
                    make_span::<16>(Ptr::new(rt::literal(b"asyncStackTrace\0"))),
                    out_async_stack_trace,
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<StackTraceId>>(
                    make_span::<18>(Ptr::new(rt::literal(b"asyncStackTraceId\0"))),
                    out_async_stack_trace_id,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeParams {
    pub terminate_on_resume: optional_2<bool>,
}

impl ResumeParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { terminate_on_resume: optional_2::new() } }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ResumeParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"terminateOnResume".as_ptr()), __size: 17 },
        is_optional: true,
        deserializer: Some(ResumeParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ResumeParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<ResumeParams>().terminate_on_resume.p(),
        )
    }
}

pub static RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RESUME_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn resume(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = ResumeParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().resume(response, params.terminate_on_resume);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParams {
    pub script_id: String16,
    pub query: String16,
    pub case_sensitive: optional_2<bool>,
    pub is_regex: optional_2<bool>,
}

impl SearchInContentParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_id: String16::new(),
            query: String16::new(),
            case_sensitive: optional_2::new(),
            is_regex: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.query.destroy();
        self.script_id.destroy();
    }
}

impl rt::Destroy for SearchInContentParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SearchInContentParams) { SearchInContentParams::destroy(&*this) }
}

impl SearchInContentParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SearchInContentParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"caseSensitive".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"isRegex".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"query".as_ptr()), __size: 5 },
            is_optional: false,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(SearchInContentParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<SearchInContentParams>().case_sensitive.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<SearchInContentParams>().is_regex.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SearchInContentParams>().query.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchInContentParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SearchInContentParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SearchInContentParams>().script_id.p())
    }
}

pub static SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SEARCH_IN_CONTENT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn search_in_content(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SearchInContentParams, params = SearchInContentParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>, out_result = unique_ptr::<VectorSearchMatch_2, default_delete<VectorSearchMatch_2>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().search_in_content(
            response,
            params.script_id.p(),
            params.query.p(),
            params.case_sensitive,
            params.is_regex,
            out_result.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorSearchMatch_2>>(
                    make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
                    out_result,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetAsyncCallStackDepthParams {
    pub max_depth: i32,
}

impl SetAsyncCallStackDepthParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetAsyncCallStackDepthParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"maxDepth".as_ptr()), __size: 8 },
    is_optional: false,
    deserializer: Some(SetAsyncCallStackDepthParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetAsyncCallStackDepthParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetAsyncCallStackDepthParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<SetAsyncCallStackDepthParams>().max_depth.p())
    }
}

pub static SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_ASYNC_CALL_STACK_DEPTH_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_async_call_stack_depth(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetAsyncCallStackDepthParams);
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_async_call_stack_depth(response, params.max_depth);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn destroy(&self) { self.unique_ids.destroy::<(), (), (), ()>(); }
}

impl rt::Destroy for SetBlackboxExecutionContextsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBlackboxExecutionContextsParams) {
        SetBlackboxExecutionContextsParams::destroy(&*this)
    }
}

impl SetBlackboxExecutionContextsParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBlackboxExecutionContextsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"uniqueIds".as_ptr()), __size: 9 },
    is_optional: false,
    deserializer: Some(SetBlackboxExecutionContextsParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxExecutionContextsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBlackboxExecutionContextsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrString16Vector>::deserialize(
            __state,
            __obj.cast::<SetBlackboxExecutionContextsParams>().unique_ids.p(),
        )
    }
}

pub static SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BLACKBOX_EXECUTION_CONTEXTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_blackbox_execution_contexts(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBlackboxExecutionContextsParams, params = SetBlackboxExecutionContextsParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend
            .cast::<V8DebuggerAgentImpl>()
            .set_blackbox_execution_contexts(response, UniquePtrString16Vector::new_move(params.unique_ids.p()));
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxPatternsParams {
    pub patterns: UniquePtrString16Vector,
    pub skip_anonymous: optional_2<bool>,
}

impl SetBlackboxPatternsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { patterns: UniquePtrString16Vector::new(), skip_anonymous: optional_2::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.patterns.destroy::<(), (), (), ()>(); }
}

impl rt::Destroy for SetBlackboxPatternsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBlackboxPatternsParams) { SetBlackboxPatternsParams::destroy(&*this) }
}

impl SetBlackboxPatternsParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBlackboxPatternsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"patterns".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(SetBlackboxPatternsParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"skipAnonymous".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(SetBlackboxPatternsParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxPatternsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBlackboxPatternsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<UniquePtrString16Vector>::deserialize(
            __state,
            __obj.cast::<SetBlackboxPatternsParams>().patterns.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<SetBlackboxPatternsParams>().skip_anonymous.p(),
        )
    }
}

pub static SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BLACKBOX_PATTERNS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_blackbox_patterns(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBlackboxPatternsParams, params = SetBlackboxPatternsParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_blackbox_patterns(
            response,
            UniquePtrString16Vector::new_move(params.patterns.p()),
            params.skip_anonymous,
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn new() -> Self { Self { script_id: String16::new(), positions: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.positions.destroy::<(), (), (), ()>();
        self.script_id.destroy();
    }
}

impl rt::Destroy for SetBlackboxedRangesParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBlackboxedRangesParams) { SetBlackboxedRangesParams::destroy(&*this) }
}

impl SetBlackboxedRangesParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBlackboxedRangesParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"positions".as_ptr()), __size: 9 },
            is_optional: false,
            deserializer: Some(SetBlackboxedRangesParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(SetBlackboxedRangesParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxedRangesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBlackboxedRangesParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<
            unique_ptr<VectorScriptPosition, default_delete<VectorScriptPosition>>,
        >::deserialize(__state, __obj.cast::<SetBlackboxedRangesParams>().positions.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBlackboxedRangesParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBlackboxedRangesParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SetBlackboxedRangesParams>().script_id.p())
    }
}

pub static SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BLACKBOXED_RANGES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_blackboxed_ranges(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBlackboxedRangesParams, params = SetBlackboxedRangesParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_blackboxed_ranges(
            response,
            params.script_id.p(),
            unique_ptr::new_move(params.positions.p()),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn new() -> Self { Self { location: unique_ptr::new(), condition: OptionalString16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.condition.destroy();
        self.location.destroy::<(), (), (), ()>();
    }
}

impl rt::Destroy for SetBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBreakpointParams) { SetBreakpointParams::destroy(&*this) }
}

impl SetBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"condition".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(SetBreakpointParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"location".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(SetBreakpointParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<SetBreakpointParams>().condition.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<Location, default_delete<Location>>>::deserialize(
            __state,
            __obj.cast::<SetBreakpointParams>().location.p(),
        )
    }
}

pub static SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SET_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoint(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBreakpointParams, params = SetBreakpointParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<Location, default_delete<Location>>, out_actual_location = unique_ptr::<Location, default_delete<Location>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            let a = unique_ptr::new_move(params.location.p());
            rt::object!(t = OptionalString16::construct_move(params.condition.p()));
            m_backend.cast::<V8DebuggerAgentImpl>().set_breakpoint(
                response,
                a,
                t,
                out_breakpoint_id.p(),
                out_actual_location.p(),
            );
        }
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<13>(Ptr::new(rt::literal(b"breakpointId\0"))),
                    out_breakpoint_id.p(),
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<Location>>(
                    make_span::<15>(Ptr::new(rt::literal(b"actualLocation\0"))),
                    out_actual_location,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub unsafe fn destroy(&self) { self.instrumentation.destroy(); }
}

impl rt::Destroy for SetInstrumentationBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetInstrumentationBreakpointParams) {
        SetInstrumentationBreakpointParams::destroy(&*this)
    }
}

impl SetInstrumentationBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetInstrumentationBreakpointParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"instrumentation".as_ptr()), __size: 15 },
    is_optional: false,
    deserializer: Some(SetInstrumentationBreakpointParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetInstrumentationBreakpointParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetInstrumentationBreakpointParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            __obj.cast::<SetInstrumentationBreakpointParams>().instrumentation.p(),
        )
    }
}

pub static SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_INSTRUMENTATION_BREAKPOINT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_instrumentation_breakpoint(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetInstrumentationBreakpointParams, params = SetInstrumentationBreakpointParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_instrumentation_breakpoint(
            response,
            params.instrumentation.p(),
            out_breakpoint_id.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<13>(Ptr::new(rt::literal(b"breakpointId\0"))),
                    out_breakpoint_id.p(),
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub column_number: optional_2<i32>,
    pub condition: OptionalString16,
}

impl SetBreakpointByUrlParams {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().url = OptionalString16::new();
        self.m().url_regex = OptionalString16::new();
        self.m().script_hash = OptionalString16::new();
        self.m().column_number = optional_2::<i32>::new();
        self.m().condition = OptionalString16::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.condition.destroy();
        self.script_hash.destroy();
        self.url_regex.destroy();
        self.url.destroy();
    }
}

impl rt::Destroy for SetBreakpointByUrlParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBreakpointByUrlParams) { SetBreakpointByUrlParams::destroy(&*this) }
}

impl SetBreakpointByUrlParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointByUrlParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"columnNumber".as_ptr()), __size: 12 },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"condition".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"lineNumber".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptHash".as_ptr()), __size: 10 },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"url".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"urlRegex".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(SetBreakpointByUrlParamsDeserializerDescriptorClosure_6::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<SetBreakpointByUrlParams>().column_number.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<SetBreakpointByUrlParams>().condition.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<SetBreakpointByUrlParams>().line_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointByUrlParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SetBreakpointByUrlParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<SetBreakpointByUrlParams>().script_hash.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<SetBreakpointByUrlParams>().url.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<SetBreakpointByUrlParams>().url_regex.p(),
        )
    }
}

pub static SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BREAKPOINT_BY_URL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoint_by_url(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = SetBreakpointByUrlParams::construct());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<VectorLocation, default_delete<VectorLocation>>, out_locations = unique_ptr::<VectorLocation, default_delete<VectorLocation>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            let line_number = params.line_number;
            rt::object!(t = OptionalString16::construct_move(params.url.p()));
            rt::object!(t_2 = OptionalString16::construct_move(params.url_regex.p()));
            rt::object!(t_3 = OptionalString16::construct_move(params.script_hash.p()));
            let column_number = params.column_number;
            rt::object!(t_4 = OptionalString16::construct_move(params.condition.p()));
            rt::object!(String16, t_5 = convert_associated_data(dispatchable.associated_data()));
            m_backend.cast::<V8DebuggerAgentImpl>().set_breakpoint_by_url(
                response,
                line_number,
                t,
                t_2,
                t_3,
                column_number,
                t_4,
                t_5,
                out_breakpoint_id.p(),
                out_locations.p(),
            );
        }
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<13>(Ptr::new(rt::literal(b"breakpointId\0"))),
                    out_breakpoint_id.p(),
                );
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorLocation>>(
                    make_span::<10>(Ptr::new(rt::literal(b"locations\0"))),
                    out_locations,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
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
    pub unsafe fn destroy(&self) {
        self.condition.destroy();
        self.object_id.destroy();
    }
}

impl rt::Destroy for SetBreakpointOnFunctionCallParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBreakpointOnFunctionCallParams) {
        SetBreakpointOnFunctionCallParams::destroy(&*this)
    }
}

impl SetBreakpointOnFunctionCallParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointOnFunctionCallParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 2],
> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"condition".as_ptr()), __size: 9 },
        is_optional: true,
        deserializer: Some(SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure_2::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<SetBreakpointOnFunctionCallParams>().condition.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetBreakpointOnFunctionCallParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            __obj.cast::<SetBreakpointOnFunctionCallParams>().object_id.p(),
        )
    }
}

pub static SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BREAKPOINT_ON_FUNCTION_CALL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoint_on_function_call(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetBreakpointOnFunctionCallParams, params = SetBreakpointOnFunctionCallParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_breakpoint_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            rt::object!(t = OptionalString16::construct_move(params.condition.p()));
            m_backend.cast::<V8DebuggerAgentImpl>().set_breakpoint_on_function_call(
                response,
                params.object_id.p(),
                t,
                out_breakpoint_id.p(),
            );
        }
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<13>(Ptr::new(rt::literal(b"breakpointId\0"))),
                    out_breakpoint_id.p(),
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointsActiveParams {
    pub active: bool,
}

impl SetBreakpointsActiveParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetBreakpointsActiveParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"active".as_ptr()), __size: 6 },
        is_optional: false,
        deserializer: Some(SetBreakpointsActiveParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetBreakpointsActiveParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetBreakpointsActiveParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<SetBreakpointsActiveParams>().active.p())
    }
}

pub static SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_BREAKPOINTS_ACTIVE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_breakpoints_active(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetBreakpointsActiveParams);
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_breakpoints_active(response, params.active);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn destroy(&self) { self.state.destroy(); }
}

impl rt::Destroy for SetPauseOnExceptionsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPauseOnExceptionsParams) { SetPauseOnExceptionsParams::destroy(&*this) }
}

impl SetPauseOnExceptionsParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetPauseOnExceptionsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"state".as_ptr()), __size: 5 },
        is_optional: false,
        deserializer: Some(SetPauseOnExceptionsParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPauseOnExceptionsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetPauseOnExceptionsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SetPauseOnExceptionsParams>().state.p())
    }
}

pub static SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_PAUSE_ON_EXCEPTIONS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_pause_on_exceptions(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetPauseOnExceptionsParams, params = SetPauseOnExceptionsParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_pause_on_exceptions(response, params.state.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn new() -> Self { Self { new_value: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.new_value.destroy::<(), (), (), ()>(); }
}

impl rt::Destroy for SetReturnValueParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetReturnValueParams) { SetReturnValueParams::destroy(&*this) }
}

impl SetReturnValueParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetReturnValueParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"newValue".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(SetReturnValueParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetReturnValueParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetReturnValueParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CallArgument, default_delete<CallArgument>>>::deserialize(
            __state,
            __obj.cast::<SetReturnValueParams>().new_value.p(),
        )
    }
}

pub static SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_RETURN_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_return_value(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetReturnValueParams, params = SetReturnValueParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend
            .cast::<V8DebuggerAgentImpl>()
            .set_return_value(response, unique_ptr::new_move(params.new_value.p()));
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParams {
    pub script_id: String16,
    pub script_source: String16,
    pub dry_run: optional_2<bool>,
    pub allow_top_frame_editing: optional_2<bool>,
}

impl SetScriptSourceParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_id: String16::new(),
            script_source: String16::new(),
            dry_run: optional_2::new(),
            allow_top_frame_editing: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.script_source.destroy();
        self.script_id.destroy();
    }
}

impl rt::Destroy for SetScriptSourceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetScriptSourceParams) { SetScriptSourceParams::destroy(&*this) }
}

impl SetScriptSourceParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetScriptSourceParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"allowTopFrameEditing".as_ptr()), __size: 20 },
            is_optional: true,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"dryRun".as_ptr()), __size: 6 },
            is_optional: true,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptSource".as_ptr()), __size: 12 },
            is_optional: false,
            deserializer: Some(SetScriptSourceParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<SetScriptSourceParams>().allow_top_frame_editing.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<SetScriptSourceParams>().dry_run.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SetScriptSourceParams>().script_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetScriptSourceParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SetScriptSourceParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SetScriptSourceParams>().script_source.p())
    }
}

pub static SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_SCRIPT_SOURCE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_script_source(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetScriptSourceParams, params = SetScriptSourceParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorCallFrame, default_delete<VectorCallFrame>>, out_call_frames = unique_ptr::<VectorCallFrame, default_delete<VectorCallFrame>>::new());
        let mut out_stack_changed = optional_2::<bool>::new();
        rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, out_async_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new());
        rt::scoped!(unique_ptr<StackTraceId, default_delete<StackTraceId>>, out_async_stack_trace_id = unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new());
        rt::scoped!(String16, out_status = String16::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_script_source(
            response,
            params.script_id.p(),
            params.script_source.p(),
            params.dry_run,
            params.allow_top_frame_editing,
            out_call_frames.p(),
            out_stack_changed.p(),
            out_async_stack_trace.p(),
            out_async_stack_trace_id.p(),
            out_status.p(),
            out_exception_details.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorCallFrame>>(
                    make_span::<11>(Ptr::new(rt::literal(b"callFrames\0"))),
                    out_call_frames,
                );
                serializer.add_field_optional::<_, ProtocolTypeTraitsBool>(
                    make_span::<13>(Ptr::new(rt::literal(b"stackChanged\0"))),
                    out_stack_changed.p(),
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<StackTrace>>(
                    make_span::<16>(Ptr::new(rt::literal(b"asyncStackTrace\0"))),
                    out_async_stack_trace,
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<StackTraceId>>(
                    make_span::<18>(Ptr::new(rt::literal(b"asyncStackTraceId\0"))),
                    out_async_stack_trace_id,
                );
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<7>(Ptr::new(rt::literal(b"status\0"))),
                    out_status.p(),
                );
                serializer.add_field::<_, _, ProtocolTypeTraits<ExceptionDetails>>(
                    make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
                    out_exception_details,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSkipAllPausesParams {
    pub skip: bool,
}

impl SetSkipAllPausesParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetSkipAllPausesParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"skip".as_ptr()), __size: 4 },
        is_optional: false,
        deserializer: Some(SetSkipAllPausesParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSkipAllPausesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetSkipAllPausesParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<SetSkipAllPausesParams>().skip.p())
    }
}

pub static SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_SKIP_ALL_PAUSES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_skip_all_pauses(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetSkipAllPausesParams);
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_skip_all_pauses(response, params.skip);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
            new_value: unique_ptr::new(),
            call_frame_id: String16::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.call_frame_id.destroy();
        self.new_value.destroy::<(), (), (), ()>();
        self.variable_name.destroy();
    }
}

impl rt::Destroy for SetVariableValueParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetVariableValueParams) { SetVariableValueParams::destroy(&*this) }
}

impl SetVariableValueParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetVariableValueParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"callFrameId".as_ptr()), __size: 11 },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"newValue".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scopeNumber".as_ptr()), __size: 11 },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"variableName".as_ptr()), __size: 12 },
            is_optional: false,
            deserializer: Some(SetVariableValueParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SetVariableValueParams>().call_frame_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CallArgument, default_delete<CallArgument>>>::deserialize(
            __state,
            __obj.cast::<SetVariableValueParams>().new_value.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<SetVariableValueParams>().scope_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetVariableValueParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SetVariableValueParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SetVariableValueParams>().variable_name.p())
    }
}

pub static SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_VARIABLE_VALUE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_variable_value(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(SetVariableValueParams, params = SetVariableValueParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().set_variable_value(
            response,
            params.scope_number,
            params.variable_name.p(),
            unique_ptr::new_move(params.new_value.p()),
            params.call_frame_id.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepIntoParams {
    pub break_on_async_call: optional_2<bool>,
    pub skip_list: unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>,
}

impl StepIntoParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { break_on_async_call: optional_2::new(), skip_list: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.skip_list.destroy::<(), (), (), ()>(); }
}

impl rt::Destroy for StepIntoParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut StepIntoParams) { StepIntoParams::destroy(&*this) }
}

impl StepIntoParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StepIntoParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"breakOnAsyncCall".as_ptr()), __size: 16 },
            is_optional: true,
            deserializer: Some(StepIntoParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"skipList".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(StepIntoParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepIntoParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StepIntoParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StepIntoParams>().break_on_async_call.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>>::deserialize(__state, __obj.cast::<StepIntoParams>().skip_list.p())
    }
}

pub static STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STEP_INTO_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn step_into(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(StepIntoParams, params = StepIntoParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().step_into(
            response,
            params.break_on_async_call,
            unique_ptr::new_move(params.skip_list.p()),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }

    pub unsafe fn step_out(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().step_out(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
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
    pub unsafe fn new() -> Self { Self { skip_list: unique_ptr::new(), enter_ranges: unique_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.enter_ranges.destroy::<(), (), (), ()>();
        self.skip_list.destroy::<(), (), (), ()>();
    }
}

impl rt::Destroy for StepOverParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut StepOverParams) { StepOverParams::destroy(&*this) }
}

impl StepOverParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StepOverParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"enterRanges".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(StepOverParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"skipList".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(StepOverParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepOverParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StepOverParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>>::deserialize(__state, __obj.cast::<StepOverParams>().enter_ranges.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepOverParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StepOverParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorLocationRange, default_delete<VectorLocationRange>>>::deserialize(__state, __obj.cast::<StepOverParams>().skip_list.p())
    }
}

pub static STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STEP_OVER_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn step_over(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(StepOverParams, params = StepOverParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8DebuggerAgentImpl>().step_over(
            response,
            unique_ptr::new_move(params.skip_list.p()),
            unique_ptr::new_move(params.enter_ranges.p()),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> Ptr<VectorU8PairU8> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects =
            rt::new_at(rt::operator_new(size_of::<VectorU8PairU8>()).cast::<VectorU8PairU8>(), VectorU8PairU8::new());
        *SORTED_REDIRECTS_REDIRECTS.p().m() = redirects;
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<Ptr<VectorU8PairU8>> = rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Dispatcher {
    pub unsafe fn wire(uber: Ptr<UberDispatcher>, backend: Ptr<Backend>) {
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_domain_dispatcher_impl_2(uber.channel(), backend));
        uber.wire_backend(
            span_from(c"Debugger".p()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(dispatcher.p()),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/gen/src/inspector/protocol/Debugger.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
