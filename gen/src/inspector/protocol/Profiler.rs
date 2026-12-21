// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Profiler.cpp, gen/src/inspector/protocol/Profiler.h

use std::ptr;
use crate::gen_::src::inspector::protocol::Debugger::Location;
use crate::gen_::src::inspector::protocol::Runtime::CallFrame;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrI32VectorDefaultDelete, allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalString16, optional_2};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorCoverageRange, VectorFunctionCoverage, VectorPositionTickInfo, VectorProfileNode, VectorScriptCoverage,
    VectorU8PairMember, VectorU8PairU8, vector,
};
use crate::src::copies::lib::memory::make_unique_domain_dispatcher_impl_4;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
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
use rt::{Place as _, Ptr, Text as _};

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode {
    pub base: ProtocolObject<ProfileNode>,
    pub m_id: i32,
    pub m_call_frame: unique_ptr<CallFrame, default_delete<CallFrame>>,
    pub m_hit_count: optional_2<i32>,
    pub m_children: UniquePtrI32VectorDefaultDelete,
    pub m_deopt_reason: OptionalString16,
    pub m_position_ticks: unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>,
}

rt::derives!(ProfileNode, base: ProtocolObject<ProfileNode>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ProfileNode, default_delete<ProfileNode>>,
}

impl ProfileNodeBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<ProfileNode, default_delete<ProfileNode>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl ProfileNodeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ProfileNode>()).cast::<ProfileNode>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(
        &self,
        mut value: unique_ptr<CallFrame, default_delete<CallFrame>>,
    ) -> Ptr<ProfileNodeBuilder<4>> {
        let _value = rt::guard(value.p());
        self.m_result.set_call_frame(unique_ptr::new_move(value.p()));
        self.cast_state::<4>()
    }
}

impl<const STATE: i32> ProfileNodeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ProfileNodeBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ProfileNodeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileNodeBuilder<0>) { ProfileNodeBuilder::<0>::destroy(&*this) }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn create() -> ProfileNodeBuilder<0> { ProfileNodeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeVtable {
    pub append_serialized: unsafe fn(*const ProfileNode, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ProfileNode),
    pub delete: unsafe fn(*mut ProfileNode),
}

pub static PROFILE_NODE_VTABLE: rt::Const<(rt::VTable<ProfileNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProfileNodeVtable {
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
pub struct Profile {
    pub base: ProtocolObject<Profile>,
    pub m_nodes: unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>,
    pub m_start_time: f64,
    pub m_end_time: f64,
    pub m_samples: UniquePtrI32VectorDefaultDelete,
    pub m_time_deltas: UniquePtrI32VectorDefaultDelete,
}

rt::derives!(Profile, base: ProtocolObject<Profile>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileBuilder<const STATE: i32> {
    pub m_result: unique_ptr<Profile, default_delete<Profile>>,
}

impl ProfileBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<Profile, default_delete<Profile>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_samples(&self, mut value: UniquePtrI32VectorDefaultDelete) -> Ptr<Self> {
        let _value = rt::guard(value.p());
        self.m_result.set_samples(UniquePtrI32VectorDefaultDelete::new_move(value.p()));
        self.p()
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_time_deltas(&self, mut value: UniquePtrI32VectorDefaultDelete) -> Ptr<Self> {
        let _value = rt::guard(value.p());
        self.m_result.set_time_deltas(UniquePtrI32VectorDefaultDelete::new_move(value.p()));
        self.p()
    }
}

impl ProfileBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<Profile>()).cast::<Profile>(),
                Profile::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_nodes(
        &self,
        mut value: unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>,
    ) -> Ptr<ProfileBuilder<2>> {
        let _value = rt::guard(value.p());
        self.m_result.set_nodes(unique_ptr::new_move(value.p()));
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ProfileBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ProfileBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ProfileBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileBuilder<0>) { ProfileBuilder::<0>::destroy(&*this) }
}

impl Profile {
    #[inline]
    pub unsafe fn create() -> ProfileBuilder<0> { ProfileBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileVtable {
    pub append_serialized: unsafe fn(*const Profile, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Profile),
    pub delete: unsafe fn(*mut Profile),
}

pub static PROFILE_VTABLE: rt::Const<(rt::VTable<ProfileVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProfileVtable {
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
pub struct PositionTickInfo {
    pub base: ProtocolObject<PositionTickInfo>,
    pub m_line: i32,
    pub m_ticks: i32,
}

rt::derives!(PositionTickInfo, base: ProtocolObject<PositionTickInfo>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoBuilder<const STATE: i32> {
    pub m_result: unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>,
}

impl PositionTickInfoBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl PositionTickInfoBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<PositionTickInfo>()).cast::<PositionTickInfo>(),
                PositionTickInfo::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line(&self, value: i32) -> Ptr<PositionTickInfoBuilder<2>> {
        self.m_result.set_line(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> PositionTickInfoBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<PositionTickInfoBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for PositionTickInfoBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PositionTickInfoBuilder<0>) { PositionTickInfoBuilder::<0>::destroy(&*this) }
}

impl PositionTickInfo {
    #[inline]
    pub unsafe fn create() -> PositionTickInfoBuilder<0> { PositionTickInfoBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoVtable {
    pub append_serialized: unsafe fn(*const PositionTickInfo, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut PositionTickInfo),
    pub delete: unsafe fn(*mut PositionTickInfo),
}

pub static POSITION_TICK_INFO_VTABLE: rt::Const<(rt::VTable<PositionTickInfoVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PositionTickInfoVtable {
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
pub struct CoverageRange {
    pub base: ProtocolObject<CoverageRange>,
    pub m_start_offset: i32,
    pub m_end_offset: i32,
    pub m_count: i32,
}

rt::derives!(CoverageRange, base: ProtocolObject<CoverageRange>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeBuilder<const STATE: i32> {
    pub m_result: unique_ptr<CoverageRange, default_delete<CoverageRange>>,
}

impl CoverageRangeBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<CoverageRange, default_delete<CoverageRange>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl CoverageRangeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<CoverageRange>()).cast::<CoverageRange>(),
                CoverageRange::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_offset(&self, value: i32) -> Ptr<CoverageRangeBuilder<2>> {
        self.m_result.set_start_offset(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> CoverageRangeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<CoverageRangeBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for CoverageRangeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageRangeBuilder<0>) { CoverageRangeBuilder::<0>::destroy(&*this) }
}

impl CoverageRange {
    #[inline]
    pub unsafe fn create() -> CoverageRangeBuilder<0> { CoverageRangeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeVtable {
    pub append_serialized: unsafe fn(*const CoverageRange, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut CoverageRange),
    pub delete: unsafe fn(*mut CoverageRange),
}

pub static COVERAGE_RANGE_VTABLE: rt::Const<(rt::VTable<CoverageRangeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CoverageRangeVtable {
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
pub struct FunctionCoverage {
    pub base: ProtocolObject<FunctionCoverage>,
    pub m_function_name: String16,
    pub m_ranges: unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>,
    pub m_is_block_coverage: bool,
}

rt::derives!(FunctionCoverage, base: ProtocolObject<FunctionCoverage>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageBuilder<const STATE: i32> {
    pub m_result: unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>,
}

impl FunctionCoverageBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl FunctionCoverageBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<FunctionCoverage>()).cast::<FunctionCoverage>(),
                FunctionCoverage::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(&self, value: Ptr<String16>) -> Ptr<FunctionCoverageBuilder<2>> {
        self.m_result.set_function_name(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> FunctionCoverageBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<FunctionCoverageBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for FunctionCoverageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionCoverageBuilder<0>) { FunctionCoverageBuilder::<0>::destroy(&*this) }
}

impl FunctionCoverage {
    #[inline]
    pub unsafe fn create() -> FunctionCoverageBuilder<0> { FunctionCoverageBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageVtable {
    pub append_serialized: unsafe fn(*const FunctionCoverage, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut FunctionCoverage),
    pub delete: unsafe fn(*mut FunctionCoverage),
}

pub static FUNCTION_COVERAGE_VTABLE: rt::Const<(rt::VTable<FunctionCoverageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FunctionCoverageVtable {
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
pub struct ScriptCoverage {
    pub base: ProtocolObject<ScriptCoverage>,
    pub m_script_id: String16,
    pub m_url: String16,
    pub m_functions: unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>,
}

rt::derives!(ScriptCoverage, base: ProtocolObject<ScriptCoverage>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>,
}

impl ScriptCoverageBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl ScriptCoverageBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<ScriptCoverage>()).cast::<ScriptCoverage>(),
                ScriptCoverage::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) -> Ptr<ScriptCoverageBuilder<2>> {
        self.m_result.set_script_id(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ScriptCoverageBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ScriptCoverageBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ScriptCoverageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCoverageBuilder<0>) { ScriptCoverageBuilder::<0>::destroy(&*this) }
}

impl ScriptCoverage {
    #[inline]
    pub unsafe fn create() -> ScriptCoverageBuilder<0> { ScriptCoverageBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageVtable {
    pub append_serialized: unsafe fn(*const ScriptCoverage, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ScriptCoverage),
    pub delete: unsafe fn(*mut ScriptCoverage),
}

pub static SCRIPT_COVERAGE_VTABLE: rt::Const<(rt::VTable<ScriptCoverageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptCoverageVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl ProfileNode {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProfileNodeVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROFILE_NODE_VTABLE));
        self.m_position_ticks.destroy::<(), (), (), ()>();
        self.m_deopt_reason.destroy();
        self.m_children.destroy::<(), (), (), ()>();
        self.m_call_frame.destroy::<(), (), (), ()>();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: i32) { self.m().m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(&self, mut value: unique_ptr<CallFrame, default_delete<CallFrame>>) {
        let _value = rt::guard(value.p());
        self.m_call_frame.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_hit_count(&self, value: i32) { self.m().m_hit_count = optional_2::from_value_2(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_children(&self, mut value: UniquePtrI32VectorDefaultDelete) {
        let _value = rt::guard(value.p());
        self.m_children.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_deopt_reason(&self, value: Ptr<String16>) { self.m_deopt_reason.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_position_ticks(
        &self,
        mut value: unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_position_ticks.assign_move::<(), (), ()>(value.p());
    }
}

impl ProfileNodeBuilder<4> {
    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: i32) -> Ptr<ProfileNodeBuilder<6>> {
        self.m_result.set_id(value);
        self.cast_state::<6>()
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_hit_count(&self, value: i32) -> Ptr<Self> {
        self.m_result.set_hit_count(value);
        self.p()
    }
}

impl ProfileNode {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(PROFILE_NODE_VTABLE));
        self.m().m_call_frame = unique_ptr::<CallFrame, default_delete<CallFrame>>::new();
        self.m().m_hit_count = optional_2::<i32>::new();
        self.m().m_children = UniquePtrI32VectorDefaultDelete::new();
        self.m().m_deopt_reason = OptionalString16::new();
        self.m().m_position_ticks = unique_ptr::<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>::new();
        self.m().m_id = 0;
    }
}

impl Profile {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProfileVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROFILE_VTABLE));
        self.m_time_deltas.destroy::<(), (), (), ()>();
        self.m_samples.destroy::<(), (), (), ()>();
        self.m_nodes.destroy::<(), (), (), ()>();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_nodes(&self, mut value: unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>) {
        let _value = rt::guard(value.p());
        self.m_nodes.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_time(&self, value: f64) { self.m().m_start_time = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_end_time(&self, value: f64) { self.m().m_end_time = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_samples(&self, mut value: UniquePtrI32VectorDefaultDelete) {
        let _value = rt::guard(value.p());
        self.m_samples.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_time_deltas(&self, mut value: UniquePtrI32VectorDefaultDelete) {
        let _value = rt::guard(value.p());
        self.m_time_deltas.assign_move::<(), (), ()>(value.p());
    }
}

impl ProfileBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_start_time(&self, value: f64) -> Ptr<ProfileBuilder<6>> {
        self.m_result.set_start_time(value);
        self.cast_state::<6>()
    }
}

impl ProfileBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_end_time(&self, value: f64) -> Ptr<ProfileBuilder<14>> {
        self.m_result.set_end_time(value);
        self.cast_state::<14>()
    }
}

impl Profile {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_nodes: unique_ptr::new(),
            m_start_time: 0.0,
            m_end_time: 0.0,
            m_samples: UniquePtrI32VectorDefaultDelete::new(),
            m_time_deltas: UniquePtrI32VectorDefaultDelete::new(),
        };
        this.vptr = Ptr::new(rt::table!(PROFILE_VTABLE));
        this.m_start_time = 0.0;
        this.m_end_time = 0.0;
        this
    }
}

impl PositionTickInfo {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PositionTickInfoVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) { ProtocolObject::<Self>::destroy(self); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line(&self, value: i32) { self.m().m_line = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_ticks(&self, value: i32) { self.m().m_ticks = value; }
}

impl PositionTickInfoBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_ticks(&self, value: i32) -> Ptr<PositionTickInfoBuilder<6>> {
        self.m_result.set_ticks(value);
        self.cast_state::<6>()
    }
}

impl PositionTickInfo {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_line: 0, m_ticks: 0 };
        this.vptr = Ptr::new(rt::table!(POSITION_TICK_INFO_VTABLE));
        this.m_line = 0;
        this.m_ticks = 0;
        this
    }
}

rt::forward!(PositionTickInfo as New: new() -> Self = Self::new);

impl CoverageRange {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CoverageRangeVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) { ProtocolObject::<Self>::destroy(self); }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_offset(&self, value: i32) { self.m().m_start_offset = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_end_offset(&self, value: i32) { self.m().m_end_offset = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_count(&self, value: i32) { self.m().m_count = value; }
}

impl CoverageRangeBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_end_offset(&self, value: i32) -> Ptr<CoverageRangeBuilder<6>> {
        self.m_result.set_end_offset(value);
        self.cast_state::<6>()
    }
}

impl CoverageRangeBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_count(&self, value: i32) -> Ptr<CoverageRangeBuilder<14>> {
        self.m_result.set_count(value);
        self.cast_state::<14>()
    }
}

impl CoverageRange {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_start_offset: 0, m_end_offset: 0, m_count: 0 };
        this.vptr = Ptr::new(rt::table!(COVERAGE_RANGE_VTABLE));
        this.m_start_offset = 0;
        this.m_end_offset = 0;
        this.m_count = 0;
        this
    }
}

rt::forward!(CoverageRange as New: new() -> Self = Self::new);

impl FunctionCoverage {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FunctionCoverageVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_COVERAGE_VTABLE));
        self.m_ranges.destroy::<(), (), (), ()>();
        self.m_function_name.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(&self, value: Ptr<String16>) { self.m_function_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_ranges(&self, mut value: unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>) {
        let _value = rt::guard(value.p());
        self.m_ranges.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_is_block_coverage(&self, value: bool) { self.m().m_is_block_coverage = value; }
}

impl FunctionCoverageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_ranges(
        &self,
        mut value: unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>,
    ) -> Ptr<FunctionCoverageBuilder<6>> {
        let _value = rt::guard(value.p());
        self.m_result.set_ranges(unique_ptr::new_move(value.p()));
        self.cast_state::<6>()
    }
}

impl FunctionCoverageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_is_block_coverage(&self, value: bool) -> Ptr<FunctionCoverageBuilder<14>> {
        self.m_result.set_is_block_coverage(value);
        self.cast_state::<14>()
    }
}

impl FunctionCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_function_name: String16::new(),
            m_ranges: unique_ptr::new(),
            m_is_block_coverage: false,
        };
        this.vptr = Ptr::new(rt::table!(FUNCTION_COVERAGE_VTABLE));
        this.m_is_block_coverage = false;
        this
    }
}

rt::forward!(FunctionCoverage as New: new() -> Self = Self::new);

impl ScriptCoverage {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ScriptCoverageVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SCRIPT_COVERAGE_VTABLE));
        self.m_functions.destroy::<(), (), (), ()>();
        self.m_url.destroy();
        self.m_script_id.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) { self.m_script_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) { self.m_url.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_functions(
        &self,
        mut value: unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_functions.assign_move::<(), (), ()>(value.p());
    }
}

impl ScriptCoverageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) -> Ptr<ScriptCoverageBuilder<6>> {
        self.m_result.set_url(value);
        self.cast_state::<6>()
    }
}

impl ScriptCoverageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_functions(
        &self,
        mut value: unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>,
    ) -> Ptr<ScriptCoverageBuilder<14>> {
        let _value = rt::guard(value.p());
        self.m_result.set_functions(unique_ptr::new_move(value.p()));
        self.cast_state::<14>()
    }
}

impl ScriptCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_script_id: String16::new(),
            m_url: String16::new(),
            m_functions: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(SCRIPT_COVERAGE_VTABLE));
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
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub get_best_effort_coverage: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
    ),
    pub set_sampling_interval: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub start: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub start_precise_coverage: unsafe fn(*mut DispatchResponse, *mut Backend, u16, u16, u16, *mut f64),
    pub stop: unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr<Profile, default_delete<Profile>>),
    pub stop_precise_coverage: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub take_precise_coverage: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
        *mut f64,
    ),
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
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
        get_best_effort_coverage: |p0, p1, p2| rt::pure_virtual(),
        set_sampling_interval: |p0, p1, p2| rt::pure_virtual(),
        start: |p0, p1| rt::pure_virtual(),
        start_precise_coverage: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        stop: |p0, p1, p2| rt::pure_virtual(),
        stop_precise_coverage: |p0, p1| rt::pure_virtual(),
        take_precise_coverage: |p0, p1, p2, p3| rt::pure_virtual(),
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

pub static DOMAIN_NAME: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Profiler"));

pub static COMMAND_PREFIX: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"Profiler."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

impl ProfileNode {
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

rt::forward!(ProfileNode as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"callFrame".as_ptr()), __size: 9 },
        is_optional: false,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"children".as_ptr()), __size: 8 },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"deoptReason".as_ptr()), __size: 11 },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"hitCount".as_ptr()), __size: 8 },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_4::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"id".as_ptr()), __size: 2 },
        is_optional: false,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_5::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"positionTicks".as_ptr()), __size: 13 },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_6::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CallFrame, default_delete<CallFrame>>>::deserialize(
            __state,
            __obj.cast::<ProfileNode>().m_call_frame.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_2 {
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
            __obj.cast::<ProfileNode>().m_children.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_3 {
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
            __obj.cast::<ProfileNode>().m_deopt_reason.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(__state, __obj.cast::<ProfileNode>().m_hit_count.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<ProfileNode>().m_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_6 {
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
            unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>,
        >::deserialize(__state, __obj.cast::<ProfileNode>().m_position_ticks.p())
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ProfileNode {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer
            .add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<3>(Ptr::new(rt::literal(b"id\0"))), self.m_id.p());
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<CallFrame>>(
            make_span::<10>(Ptr::new(rt::literal(b"callFrame\0"))),
            self.m_call_frame,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<9>(Ptr::new(rt::literal(b"hitCount\0"))),
            self.m_hit_count.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>>(
            make_span::<9>(Ptr::new(rt::literal(b"children\0"))),
            self.m_children,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"deoptReason\0"))),
            self.m_deopt_reason.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorPositionTickInfo>>(
            make_span::<14>(Ptr::new(rt::literal(b"positionTicks\0"))),
            self.m_position_ticks,
        );
        serializer.encode_stop();
    }
}

rt::forward!(ProfileNode as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Profile {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"endTime".as_ptr()), __size: 7 },
        is_optional: false,
        deserializer: Some(ProfileDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"nodes".as_ptr()), __size: 5 },
        is_optional: false,
        deserializer: Some(ProfileDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"samples".as_ptr()), __size: 7 },
        is_optional: true,
        deserializer: Some(ProfileDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"startTime".as_ptr()), __size: 9 },
        is_optional: false,
        deserializer: Some(ProfileDeserializerDescriptorClosure_4::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"timeDeltas".as_ptr()), __size: 10 },
        is_optional: true,
        deserializer: Some(ProfileDeserializerDescriptorClosure_5::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, __obj.cast::<Profile>().m_end_time.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>>::deserialize(__state, __obj.cast::<Profile>().m_nodes.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure_3 {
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
            __obj.cast::<Profile>().m_samples.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, __obj.cast::<Profile>().m_start_time.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure_5 {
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
            __obj.cast::<Profile>().m_time_deltas.p(),
        )
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Profile {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"nodes\0")),
            self.m_nodes,
            serializer,
            ProtocolTypeTraitsVector<VectorProfileNode>
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<10>(Ptr::new(rt::literal(b"startTime\0"))),
            self.m_start_time.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<8>(Ptr::new(rt::literal(b"endTime\0"))),
            self.m_end_time.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>>(
            make_span::<8>(Ptr::new(rt::literal(b"samples\0"))),
            self.m_samples,
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>>(
            make_span::<11>(Ptr::new(rt::literal(b"timeDeltas\0"))),
            self.m_time_deltas,
        );
        serializer.encode_stop();
    }
}

rt::forward!(Profile as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl PositionTickInfo {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(PositionTickInfo as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"line".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(PositionTickInfoDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"ticks".as_ptr()), __size: 5 },
            is_optional: false,
            deserializer: Some(PositionTickInfoDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PositionTickInfoDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<PositionTickInfo>().m_line.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PositionTickInfoDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<PositionTickInfo>().m_ticks.p())
    }
}

pub static POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PositionTickInfo {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer
            .add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<5>(Ptr::new(rt::literal(b"line\0"))), self.m_line.p());
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<6>(Ptr::new(rt::literal(b"ticks\0"))),
            self.m_ticks.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(PositionTickInfo as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl CoverageRange {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CoverageRange as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"count".as_ptr()), __size: 5 },
            is_optional: false,
            deserializer: Some(CoverageRangeDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"endOffset".as_ptr()), __size: 9 },
            is_optional: false,
            deserializer: Some(CoverageRangeDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"startOffset".as_ptr()), __size: 11 },
            is_optional: false,
            deserializer: Some(CoverageRangeDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CoverageRangeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<CoverageRange>().m_count.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CoverageRangeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<CoverageRange>().m_end_offset.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CoverageRangeDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<CoverageRange>().m_start_offset.p())
    }
}

pub static COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CoverageRange {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<12>(Ptr::new(rt::literal(b"startOffset\0"))),
            self.m_start_offset.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<10>(Ptr::new(rt::literal(b"endOffset\0"))),
            self.m_end_offset.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<6>(Ptr::new(rt::literal(b"count\0"))),
            self.m_count.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(CoverageRange as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl FunctionCoverage {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(FunctionCoverage as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"functionName".as_ptr()), __size: 12 },
            is_optional: false,
            deserializer: Some(FunctionCoverageDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"isBlockCoverage".as_ptr()), __size: 15 },
            is_optional: false,
            deserializer: Some(FunctionCoverageDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"ranges".as_ptr()), __size: 6 },
            is_optional: false,
            deserializer: Some(FunctionCoverageDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl FunctionCoverageDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<FunctionCoverage>().m_function_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl FunctionCoverageDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<FunctionCoverage>().m_is_block_coverage.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl FunctionCoverageDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>>::deserialize(__state, __obj.cast::<FunctionCoverage>().m_ranges.p())
    }
}

pub static FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl FunctionCoverage {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"functionName\0"))),
            self.m_function_name.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorCoverageRange>>(
            make_span::<7>(Ptr::new(rt::literal(b"ranges\0"))),
            self.m_ranges,
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsBool>(
            make_span::<16>(Ptr::new(rt::literal(b"isBlockCoverage\0"))),
            self.m_is_block_coverage.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(FunctionCoverage as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl ScriptCoverage {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"functions".as_ptr()), __size: 9 },
            is_optional: false,
            deserializer: Some(ScriptCoverageDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(ScriptCoverageDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"url".as_ptr()), __size: 3 },
            is_optional: false,
            deserializer: Some(ScriptCoverageDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ScriptCoverageDeserializerDescriptorClosure {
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
            unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>,
        >::deserialize(__state, __obj.cast::<ScriptCoverage>().m_functions.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ScriptCoverageDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ScriptCoverage>().m_script_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ScriptCoverageDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ScriptCoverage>().m_url.p())
    }
}

pub static SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ScriptCoverage {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            self.m_script_id.p(),
        );
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<4>(Ptr::new(rt::literal(b"url\0"))),
            self.m_url.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorFunctionCoverage>>(
            make_span::<10>(Ptr::new(rt::literal(b"functions\0"))),
            self.m_functions,
        );
        serializer.encode_stop();
    }
}

rt::forward!(ScriptCoverage as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn console_profile_finished(
        &self,
        id: Ptr<String16>,
        mut location: unique_ptr<Location, default_delete<Location>>,
        mut profile: unique_ptr<Profile, default_delete<Profile>>,
        title: Ptr<OptionalString16>,
    ) {
        let _location = rt::guard(location.p());
        let _profile = rt::guard(profile.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<3>(Ptr::new(rt::literal(b"id\0"))), id);
        serializer.add_field::<_, _, ProtocolTypeTraits<Location>>(
            make_span::<9>(Ptr::new(rt::literal(b"location\0"))),
            location,
        );
        serializer.add_field::<_, _, ProtocolTypeTraits<Profile>>(
            make_span::<8>(Ptr::new(rt::literal(b"profile\0"))),
            profile,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<6>(Ptr::new(rt::literal(b"title\0"))),
            title,
        );
        self.frontend_channel.send_protocol_notification(create_notification(
            c"Profiler.consoleProfileFinished".p(),
            serializer.finish(),
        ));
    }

    pub unsafe fn console_profile_started(
        &self,
        id: Ptr<String16>,
        mut location: unique_ptr<Location, default_delete<Location>>,
        title: Ptr<OptionalString16>,
    ) {
        let _location = rt::guard(location.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<3>(Ptr::new(rt::literal(b"id\0"))), id);
        serializer.add_field::<_, _, ProtocolTypeTraits<Location>>(
            make_span::<9>(Ptr::new(rt::literal(b"location\0"))),
            location,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<6>(Ptr::new(rt::literal(b"title\0"))),
            title,
        );
        self.frontend_channel.send_protocol_notification(create_notification(
            c"Profiler.consoleProfileStarted".p(),
            serializer.finish(),
        ));
    }

    pub unsafe fn precise_coverage_delta_update(
        &self,
        timestamp: f64,
        occasion: Ptr<String16>,
        mut result: unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
    ) {
        let _result = rt::guard(result.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<10>(Ptr::new(rt::literal(b"timestamp\0"))),
            timestamp.p(),
        );
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"occasion\0"))),
            occasion,
        );
        serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorScriptCoverage>>(
            make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
            result,
        );
        self.frontend_channel.send_protocol_notification(create_notification(
            c"Profiler.preciseCoverageDeltaUpdate".p(),
            serializer.finish(),
        ));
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

    pub unsafe fn disable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).disable(Ptr::new(p1)) }

    pub unsafe fn enable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).enable(Ptr::new(p1)) }

    pub unsafe fn get_best_effort_coverage_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_best_effort_coverage(Ptr::new(p1))
    }

    pub unsafe fn set_sampling_interval_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_sampling_interval(Ptr::new(p1))
    }

    pub unsafe fn start_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).start(Ptr::new(p1)) }

    pub unsafe fn start_precise_coverage_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).start_precise_coverage(Ptr::new(p1))
    }

    pub unsafe fn stop_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).stop(Ptr::new(p1)) }

    pub unsafe fn stop_precise_coverage_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).stop_precise_coverage(Ptr::new(p1))
    }

    pub unsafe fn take_precise_coverage_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).take_precise_coverage(Ptr::new(p1))
    }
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
                    span_from(c"disable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getBestEffortCoverage".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_best_effort_coverage_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setSamplingInterval".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_sampling_interval_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"start".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::start_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"startPreciseCoverage".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::start_precise_coverage_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stop".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::stop_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stopPreciseCoverage".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::stop_precise_coverage_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"takePreciseCoverage".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::take_precise_coverage_plain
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

    pub unsafe fn disable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().disable(response);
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

    pub unsafe fn enable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().enable(response);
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

    pub unsafe fn get_best_effort_coverage(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>, out_result = unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().get_best_effort_coverage(response, out_result.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorScriptCoverage>>(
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
pub struct SetSamplingIntervalParams {
    pub interval: i32,
}

impl SetSamplingIntervalParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetSamplingIntervalParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"interval".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(SetSamplingIntervalParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSamplingIntervalParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetSamplingIntervalParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<SetSamplingIntervalParams>().interval.p())
    }
}

pub static SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_sampling_interval(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetSamplingIntervalParams);
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().set_sampling_interval(response, params.interval);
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

    pub unsafe fn start(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().start(response);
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
pub struct StartPreciseCoverageParams {
    pub call_count: optional_2<bool>,
    pub detailed: optional_2<bool>,
    pub allow_triggered_updates: optional_2<bool>,
}

impl StartPreciseCoverageParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { call_count: optional_2::new(), detailed: optional_2::new(), allow_triggered_updates: optional_2::new() }
    }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StartPreciseCoverageParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"allowTriggeredUpdates".as_ptr()), __size: 21 },
            is_optional: true,
            deserializer: Some(StartPreciseCoverageParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"callCount".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(StartPreciseCoverageParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"detailed".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(StartPreciseCoverageParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartPreciseCoverageParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StartPreciseCoverageParamsDeserializerDescriptorClosure {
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
            __obj.cast::<StartPreciseCoverageParams>().allow_triggered_updates.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartPreciseCoverageParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StartPreciseCoverageParamsDeserializerDescriptorClosure_2 {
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
            __obj.cast::<StartPreciseCoverageParams>().call_count.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartPreciseCoverageParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl StartPreciseCoverageParamsDeserializerDescriptorClosure_3 {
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
            __obj.cast::<StartPreciseCoverageParams>().detailed.p(),
        )
    }
}

pub static START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn start_precise_coverage(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = StartPreciseCoverageParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_timestamp = 0.0f64;
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().start_precise_coverage(
            response,
            params.call_count,
            params.detailed,
            params.allow_triggered_updates,
            out_timestamp.p(),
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
                serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
                    make_span::<10>(Ptr::new(rt::literal(b"timestamp\0"))),
                    out_timestamp.p(),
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

    pub unsafe fn stop(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<Profile, default_delete<Profile>>, out_profile = unique_ptr::<Profile, default_delete<Profile>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().stop(response, out_profile.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraits<Profile>>(
                    make_span::<8>(Ptr::new(rt::literal(b"profile\0"))),
                    out_profile,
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

    pub unsafe fn stop_precise_coverage(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().stop_precise_coverage(response);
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

    pub unsafe fn take_precise_coverage(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>, out_result = unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::new());
        let mut out_timestamp = 0.0f64;
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8ProfilerAgentImpl>().take_precise_coverage(response, out_result.p(), out_timestamp.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorScriptCoverage>>(
                    make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
                    out_result,
                );
                serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
                    make_span::<10>(Ptr::new(rt::literal(b"timestamp\0"))),
                    out_timestamp.p(),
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
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_domain_dispatcher_impl_4(uber.channel(), backend));
        uber.wire_backend(
            span_from(c"Profiler".p()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(dispatcher.p()),
        );
    }
}
