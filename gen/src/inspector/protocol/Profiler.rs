// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Profiler.cpp, gen/src/inspector/protocol/Profiler.h

use crate::gen_::src::inspector::protocol::{Console, Debugger};
use crate::gen_::src::inspector::protocol::Console::AppendSerialized;
use crate::gen_::src::inspector::protocol::Debugger::{Construct, Location, New};
use crate::gen_::src::inspector::protocol::Runtime::CallFrame;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrCallFrame_2, UniquePtrCoverageRange, UniquePtrCoverageRangeUniquePtrVector, UniquePtrDeferredMessage,
    UniquePtrDomainDispatcher, UniquePtrDomainDispatcherImpl_4, UniquePtrFunctionCoverage,
    UniquePtrFunctionCoverageUniquePtrVector, UniquePtrI32Vector, UniquePtrLocation, UniquePtrPositionTickInfo,
    UniquePtrPositionTickInfoUniquePtrVector, UniquePtrProfile, UniquePtrProfileNode,
    UniquePtrProfileNodeUniquePtrVector, UniquePtrScriptCoverage, UniquePtrScriptCoverageUniquePtrVector,
    UniquePtrSerializable, UniquePtrWeakPtr, make_unique_frontend_channel,
};
use crate::lib::optional::{OptionalMoveBaseString16, optional, optional_2};
use crate::lib::span::span;
use crate::lib::utility::PairU8SpanMember;
use crate::lib::vector::{
    VectorCoverageRange, VectorFunctionCoverage, VectorI32Allocator, VectorPositionTickInfo,
    VectorProfileNodeUniquePtrAllocator, VectorScriptCoverage, VectorU8SpanPairAllocatorMember,
    VectorU8SpanPairAllocatorU8, VectorWasmType,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannelVtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeferredMessage, DeferredMessageVtable, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptorField, DeserializerState, ObjectSerializer, ProtocolObject, ProtocolTypeTraits,
    ProtocolTypeTraitsBool, ProtocolTypeTraitsF64, ProtocolTypeTraitsI32, ProtocolTypeTraitsOptional,
    ProtocolTypeTraitsUniquePtr, ProtocolTypeTraitsVector, ProtocolTypeTraitsVectorUniquePtr, ProtocolTypeTraits_2,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode {
    pub base: ProtocolObject<ProfileNode>,
    pub m_id: i32,
    pub m_call_frame: UniquePtrCallFrame_2,
    pub m_hit_count: optional<i32>,
    pub m_children: UniquePtrI32Vector,
    pub m_deopt_reason: optional_2<String16, OptionalMoveBaseString16>,
    pub m_position_ticks: UniquePtrPositionTickInfoUniquePtrVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeBuilder<const STATE: i32> {
    pub m_result: UniquePtrProfileNode,
}

impl ProfileNodeBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrProfileNode {
        UniquePtrProfileNode::new_move(&raw mut (*this).m_result)
    }
}

impl ProfileNodeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ProfileNode>()) as *mut ProfileNode;
        ProfileNode::construct(p);
        Self { m_result: UniquePtrProfileNode::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrProfileNode::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(this: *mut Self, mut value: UniquePtrCallFrame_2) -> *mut ProfileNodeBuilder<4> {
        let _value = rt::guard(&raw mut value);
        ProfileNode::set_call_frame((*this).m_result.arrow(), UniquePtrCallFrame_2::new_move(&raw mut value));
        Self::cast_state::<4>(this)
    }
}

impl<const STATE: i32> ProfileNodeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ProfileNodeBuilder<N> {
        this as *mut ProfileNodeBuilder<N>
    }
}

impl rt::Destroy for ProfileNodeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileNodeBuilder<0>) { ProfileNodeBuilder::<0>::destroy(this) }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn create() -> ProfileNodeBuilder<0> { ProfileNodeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeVtable {
    pub append_serialized: unsafe fn(*const ProfileNode, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut ProfileNode),
    pub delete: unsafe fn(*mut ProfileNode),
}

pub static PROFILE_NODE_VTABLE: rt::Const<(rt::VTable<ProfileNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProfileNodeVtable {
        append_serialized: ProfileNode::append_serialized,
        destroy: ProfileNode::destroy,
        delete: |p0| unsafe {
            ProfileNode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile {
    pub base: ProtocolObject<Profile>,
    pub m_nodes: UniquePtrProfileNodeUniquePtrVector,
    pub m_start_time: f64,
    pub m_end_time: f64,
    pub m_samples: UniquePtrI32Vector,
    pub m_time_deltas: UniquePtrI32Vector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileBuilder<const STATE: i32> {
    pub m_result: UniquePtrProfile,
}

impl ProfileBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrProfile { UniquePtrProfile::new_move(&raw mut (*this).m_result) }

    /// Defined below
    #[inline]
    pub unsafe fn set_samples(this: *mut Self, mut value: UniquePtrI32Vector) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        Profile::set_samples((*this).m_result.arrow(), UniquePtrI32Vector::new_move(&raw mut value));
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_time_deltas(this: *mut Self, mut value: UniquePtrI32Vector) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        Profile::set_time_deltas((*this).m_result.arrow(), UniquePtrI32Vector::new_move(&raw mut value));
        this
    }
}

impl ProfileBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: UniquePtrProfile::with_p(rt::new_at(
                rt::operator_new(size_of::<Profile>()) as *mut Profile,
                Profile::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrProfile::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_nodes(this: *mut Self, mut value: UniquePtrProfileNodeUniquePtrVector) -> *mut ProfileBuilder<2> {
        let _value = rt::guard(&raw mut value);
        Profile::set_nodes((*this).m_result.arrow(), UniquePtrProfileNodeUniquePtrVector::new_move(&raw mut value));
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ProfileBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ProfileBuilder<N> { this as *mut ProfileBuilder<N> }
}

impl rt::Destroy for ProfileBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileBuilder<0>) { ProfileBuilder::<0>::destroy(this) }
}

impl Profile {
    #[inline]
    pub unsafe fn create() -> ProfileBuilder<0> { ProfileBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileVtable {
    pub append_serialized: unsafe fn(*const Profile, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut Profile),
    pub delete: unsafe fn(*mut Profile),
}

pub static PROFILE_VTABLE: rt::Const<(rt::VTable<ProfileVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProfileVtable {
        append_serialized: Profile::append_serialized,
        destroy: Profile::destroy,
        delete: |p0| unsafe {
            Profile::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoBuilder<const STATE: i32> {
    pub m_result: UniquePtrPositionTickInfo,
}

impl PositionTickInfoBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrPositionTickInfo {
        UniquePtrPositionTickInfo::new_move(&raw mut (*this).m_result)
    }
}

impl PositionTickInfoBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: UniquePtrPositionTickInfo::with_p(rt::new_at(
                rt::operator_new(size_of::<PositionTickInfo>()) as *mut PositionTickInfo,
                PositionTickInfo::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrPositionTickInfo::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_line(this: *mut Self, value: i32) -> *mut PositionTickInfoBuilder<2> {
        PositionTickInfo::set_line((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> PositionTickInfoBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut PositionTickInfoBuilder<N> {
        this as *mut PositionTickInfoBuilder<N>
    }
}

impl rt::Destroy for PositionTickInfoBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PositionTickInfoBuilder<0>) { PositionTickInfoBuilder::<0>::destroy(this) }
}

impl PositionTickInfo {
    #[inline]
    pub unsafe fn create() -> PositionTickInfoBuilder<0> { PositionTickInfoBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoVtable {
    pub append_serialized: unsafe fn(*const PositionTickInfo, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut PositionTickInfo),
    pub delete: unsafe fn(*mut PositionTickInfo),
}

pub static POSITION_TICK_INFO_VTABLE: rt::Const<(rt::VTable<PositionTickInfoVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PositionTickInfoVtable {
        append_serialized: PositionTickInfo::append_serialized,
        destroy: PositionTickInfo::destroy,
        delete: |p0| unsafe {
            PositionTickInfo::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeBuilder<const STATE: i32> {
    pub m_result: UniquePtrCoverageRange,
}

impl CoverageRangeBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrCoverageRange {
        UniquePtrCoverageRange::new_move(&raw mut (*this).m_result)
    }
}

impl CoverageRangeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: UniquePtrCoverageRange::with_p(rt::new_at(
                rt::operator_new(size_of::<CoverageRange>()) as *mut CoverageRange,
                CoverageRange::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrCoverageRange::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_offset(this: *mut Self, value: i32) -> *mut CoverageRangeBuilder<2> {
        CoverageRange::set_start_offset((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> CoverageRangeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut CoverageRangeBuilder<N> {
        this as *mut CoverageRangeBuilder<N>
    }
}

impl rt::Destroy for CoverageRangeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageRangeBuilder<0>) { CoverageRangeBuilder::<0>::destroy(this) }
}

impl CoverageRange {
    #[inline]
    pub unsafe fn create() -> CoverageRangeBuilder<0> { CoverageRangeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeVtable {
    pub append_serialized: unsafe fn(*const CoverageRange, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut CoverageRange),
    pub delete: unsafe fn(*mut CoverageRange),
}

pub static COVERAGE_RANGE_VTABLE: rt::Const<(rt::VTable<CoverageRangeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CoverageRangeVtable {
        append_serialized: CoverageRange::append_serialized,
        destroy: CoverageRange::destroy,
        delete: |p0| unsafe {
            CoverageRange::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverage {
    pub base: ProtocolObject<FunctionCoverage>,
    pub m_function_name: String16,
    pub m_ranges: UniquePtrCoverageRangeUniquePtrVector,
    pub m_is_block_coverage: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageBuilder<const STATE: i32> {
    pub m_result: UniquePtrFunctionCoverage,
}

impl FunctionCoverageBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrFunctionCoverage {
        UniquePtrFunctionCoverage::new_move(&raw mut (*this).m_result)
    }
}

impl FunctionCoverageBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<FunctionCoverage>()) as *mut FunctionCoverage;
        FunctionCoverage::construct(p);
        Self { m_result: UniquePtrFunctionCoverage::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrFunctionCoverage::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, value: *const String16) -> *mut FunctionCoverageBuilder<2> {
        FunctionCoverage::set_function_name((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> FunctionCoverageBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut FunctionCoverageBuilder<N> {
        this as *mut FunctionCoverageBuilder<N>
    }
}

impl rt::Destroy for FunctionCoverageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionCoverageBuilder<0>) { FunctionCoverageBuilder::<0>::destroy(this) }
}

impl FunctionCoverage {
    #[inline]
    pub unsafe fn create() -> FunctionCoverageBuilder<0> { FunctionCoverageBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageVtable {
    pub append_serialized: unsafe fn(*const FunctionCoverage, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut FunctionCoverage),
    pub delete: unsafe fn(*mut FunctionCoverage),
}

pub static FUNCTION_COVERAGE_VTABLE: rt::Const<(rt::VTable<FunctionCoverageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionCoverageVtable {
        append_serialized: FunctionCoverage::append_serialized,
        destroy: FunctionCoverage::destroy,
        delete: |p0| unsafe {
            FunctionCoverage::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverage {
    pub base: ProtocolObject<ScriptCoverage>,
    pub m_script_id: String16,
    pub m_url: String16,
    pub m_functions: UniquePtrFunctionCoverageUniquePtrVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageBuilder<const STATE: i32> {
    pub m_result: UniquePtrScriptCoverage,
}

impl ScriptCoverageBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrScriptCoverage {
        UniquePtrScriptCoverage::new_move(&raw mut (*this).m_result)
    }
}

impl ScriptCoverageBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ScriptCoverage>()) as *mut ScriptCoverage;
        ScriptCoverage::construct(p);
        Self { m_result: UniquePtrScriptCoverage::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrScriptCoverage::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) -> *mut ScriptCoverageBuilder<2> {
        ScriptCoverage::set_script_id((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ScriptCoverageBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ScriptCoverageBuilder<N> {
        this as *mut ScriptCoverageBuilder<N>
    }
}

impl rt::Destroy for ScriptCoverageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCoverageBuilder<0>) { ScriptCoverageBuilder::<0>::destroy(this) }
}

impl ScriptCoverage {
    #[inline]
    pub unsafe fn create() -> ScriptCoverageBuilder<0> { ScriptCoverageBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageVtable {
    pub append_serialized: unsafe fn(*const ScriptCoverage, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut ScriptCoverage),
    pub delete: unsafe fn(*mut ScriptCoverage),
}

pub static SCRIPT_COVERAGE_VTABLE: rt::Const<(rt::VTable<ScriptCoverageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptCoverageVtable {
        append_serialized: ScriptCoverage::append_serialized,
        destroy: ScriptCoverage::destroy,
        delete: |p0| unsafe {
            ScriptCoverage::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ProfileNode {
    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const PROFILE_NODE_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrPositionTickInfoUniquePtrVector::destroy_6(&raw mut (*this).m_position_ticks);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_deopt_reason);
        UniquePtrI32Vector::destroy_2::<()>(&raw mut (*this).m_children);
        UniquePtrCallFrame_2::destroy::<(), (), ()>(&raw mut (*this).m_call_frame);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) { (*this).m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(this: *mut Self, mut value: UniquePtrCallFrame_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrCallFrame_2::assign_move::<(), ()>(&raw mut (*this).m_call_frame, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_hit_count(this: *mut Self, value: i32) {
        (*this).m_hit_count = optional::<i32>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_children(this: *mut Self, mut value: UniquePtrI32Vector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrI32Vector::assign_move_i32(&raw mut (*this).m_children, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_deopt_reason(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_deopt_reason,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_position_ticks(this: *mut Self, mut value: UniquePtrPositionTickInfoUniquePtrVector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrPositionTickInfoUniquePtrVector::assign_move_vector_unique_ptr_move(
            &raw mut (*this).m_position_ticks,
            &raw mut value,
        );
    }
}

impl ProfileNodeBuilder<4> {
    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) -> *mut ProfileNodeBuilder<6> {
        ProfileNode::set_id((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_hit_count(this: *mut Self, value: i32) -> *mut Self {
        ProfileNode::set_hit_count((*this).m_result.arrow(), value);
        this
    }
}

impl ProfileNode {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const PROFILE_NODE_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_call_frame = UniquePtrCallFrame_2::new();
        (*this).m_hit_count = optional::<i32>::new_2();
        (*this).m_children = UniquePtrI32Vector::new();
        (*this).m_deopt_reason = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_position_ticks = UniquePtrPositionTickInfoUniquePtrVector::new();
        (*this).m_id = 0;
    }
}

impl Construct for ProfileNode {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ProfileNode::construct(this) }
}

impl Profile {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const PROFILE_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrI32Vector::destroy_2::<()>(&raw mut (*this).m_time_deltas);
        UniquePtrI32Vector::destroy_2::<()>(&raw mut (*this).m_samples);
        UniquePtrProfileNodeUniquePtrVector::destroy_6(&raw mut (*this).m_nodes);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_nodes(this: *mut Self, mut value: UniquePtrProfileNodeUniquePtrVector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrProfileNodeUniquePtrVector::assign_move_vector_unique_ptr_move(
            &raw mut (*this).m_nodes,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_time(this: *mut Self, value: f64) { (*this).m_start_time = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_end_time(this: *mut Self, value: f64) { (*this).m_end_time = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_samples(this: *mut Self, mut value: UniquePtrI32Vector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrI32Vector::assign_move_i32(&raw mut (*this).m_samples, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_time_deltas(this: *mut Self, mut value: UniquePtrI32Vector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrI32Vector::assign_move_i32(&raw mut (*this).m_time_deltas, &raw mut value);
    }
}

impl ProfileBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_start_time(this: *mut Self, value: f64) -> *mut ProfileBuilder<6> {
        Profile::set_start_time((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl ProfileBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_end_time(this: *mut Self, value: f64) -> *mut ProfileBuilder<14> {
        Profile::set_end_time((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl Profile {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_nodes: UniquePtrProfileNodeUniquePtrVector::new(),
            m_start_time: 0.0,
            m_end_time: 0.0,
            m_samples: UniquePtrI32Vector::new(),
            m_time_deltas: UniquePtrI32Vector::new(),
        };
        this.base.base.vptr = &raw const PROFILE_VTABLE.0.0.slots as *const rt::Table;
        this.m_start_time = 0.0;
        this.m_end_time = 0.0;
        this
    }
}

impl PositionTickInfo {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line(this: *mut Self, value: i32) { (*this).m_line = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_ticks(this: *mut Self, value: i32) { (*this).m_ticks = value; }
}

impl PositionTickInfoBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_ticks(this: *mut Self, value: i32) -> *mut PositionTickInfoBuilder<6> {
        PositionTickInfo::set_ticks((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl PositionTickInfo {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_line: 0, m_ticks: 0 };
        this.base.base.vptr = &raw const POSITION_TICK_INFO_VTABLE.0.0.slots as *const rt::Table;
        this.m_line = 0;
        this.m_ticks = 0;
        this
    }
}

impl New for PositionTickInfo {
    #[inline(always)]
    unsafe fn new() -> Self { PositionTickInfo::new() }
}

impl CoverageRange {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>); }

    /// Defined below
    #[inline]
    pub unsafe fn set_start_offset(this: *mut Self, value: i32) { (*this).m_start_offset = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_end_offset(this: *mut Self, value: i32) { (*this).m_end_offset = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_count(this: *mut Self, value: i32) { (*this).m_count = value; }
}

impl CoverageRangeBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_end_offset(this: *mut Self, value: i32) -> *mut CoverageRangeBuilder<6> {
        CoverageRange::set_end_offset((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl CoverageRangeBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_count(this: *mut Self, value: i32) -> *mut CoverageRangeBuilder<14> {
        CoverageRange::set_count((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl CoverageRange {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_start_offset: 0, m_end_offset: 0, m_count: 0 };
        this.base.base.vptr = &raw const COVERAGE_RANGE_VTABLE.0.0.slots as *const rt::Table;
        this.m_start_offset = 0;
        this.m_end_offset = 0;
        this.m_count = 0;
        this
    }
}

impl New for CoverageRange {
    #[inline(always)]
    unsafe fn new() -> Self { CoverageRange::new() }
}

impl FunctionCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FUNCTION_COVERAGE_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrCoverageRangeUniquePtrVector::destroy_6(&raw mut (*this).m_ranges);
        String16::destroy(&raw mut (*this).m_function_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_function_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_ranges(this: *mut Self, mut value: UniquePtrCoverageRangeUniquePtrVector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrCoverageRangeUniquePtrVector::assign_move_vector_unique_ptr_move(
            &raw mut (*this).m_ranges,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_is_block_coverage(this: *mut Self, value: bool) { (*this).m_is_block_coverage = value; }
}

impl FunctionCoverageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_ranges(
        this: *mut Self,
        mut value: UniquePtrCoverageRangeUniquePtrVector,
    ) -> *mut FunctionCoverageBuilder<6> {
        let _value = rt::guard(&raw mut value);
        FunctionCoverage::set_ranges(
            (*this).m_result.arrow(),
            UniquePtrCoverageRangeUniquePtrVector::new_move(&raw mut value),
        );
        Self::cast_state::<6>(this)
    }
}

impl FunctionCoverageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_is_block_coverage(this: *mut Self, value: bool) -> *mut FunctionCoverageBuilder<14> {
        FunctionCoverage::set_is_block_coverage((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl FunctionCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const FUNCTION_COVERAGE_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_function_name);
        (*this).m_ranges = UniquePtrCoverageRangeUniquePtrVector::new();
        (*this).m_is_block_coverage = false;
    }
}

impl Construct for FunctionCoverage {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { FunctionCoverage::construct(this) }
}

impl ScriptCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const SCRIPT_COVERAGE_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrFunctionCoverageUniquePtrVector::destroy_6(&raw mut (*this).m_functions);
        String16::destroy(&raw mut (*this).m_url);
        String16::destroy(&raw mut (*this).m_script_id);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_script_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) { String16::assign(&raw mut (*this).m_url, value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_functions(this: *mut Self, mut value: UniquePtrFunctionCoverageUniquePtrVector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrFunctionCoverageUniquePtrVector::assign_move_vector_unique_ptr_move(
            &raw mut (*this).m_functions,
            &raw mut value,
        );
    }
}

impl ScriptCoverageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) -> *mut ScriptCoverageBuilder<6> {
        ScriptCoverage::set_url((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl ScriptCoverageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_functions(
        this: *mut Self,
        mut value: UniquePtrFunctionCoverageUniquePtrVector,
    ) -> *mut ScriptCoverageBuilder<14> {
        let _value = rt::guard(&raw mut value);
        ScriptCoverage::set_functions(
            (*this).m_result.arrow(),
            UniquePtrFunctionCoverageUniquePtrVector::new_move(&raw mut value),
        );
        Self::cast_state::<14>(this)
    }
}

impl ScriptCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const SCRIPT_COVERAGE_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_script_id);
        String16::construct(&raw mut (*this).m_url);
        (*this).m_functions = UniquePtrFunctionCoverageUniquePtrVector::new();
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
    pub unsafe fn new() -> Self { Self { vptr: &raw const BACKEND_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendVtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub get_best_effort_coverage:
        unsafe fn(*mut DispatchResponse, *mut Backend, *mut UniquePtrScriptCoverageUniquePtrVector),
    pub set_sampling_interval: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub start: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub start_precise_coverage: unsafe fn(*mut DispatchResponse, *mut Backend, u16, u16, u16, *mut f64),
    pub stop: unsafe fn(*mut DispatchResponse, *mut Backend, *mut UniquePtrProfile),
    pub stop_precise_coverage: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub take_precise_coverage:
        unsafe fn(*mut DispatchResponse, *mut Backend, *mut UniquePtrScriptCoverageUniquePtrVector, *mut f64),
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

pub static DOMAIN_NAME: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Profiler"));

pub static COMMAND_PREFIX: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"Profiler."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

impl ProfileNode {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                S_DESC.start(),
                DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 6]>() / size_of::<DeserializerDescriptorField>(),
            );
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for ProfileNode {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { ProfileNode::deserializer_descriptor() }
}

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"callFrame".as_ptr(), __size: 9, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"children".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"deoptReason".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_4::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"hitCount".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_5::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"positionTicks".as_ptr(), __size: 13, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ProfileNodeDeserializerDescriptorClosure_6::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrCallFrame_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_call_frame,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrI32Vector>::deserialize_void(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_children,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut ProfileNode)).m_deopt_reason)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_hit_count,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut ProfileNode)).m_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ProfileNodeDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrPositionTickInfoUniquePtrVector>::deserialize_unique_ptr_vector_unique_ptr_ptr(__state, &raw mut (*(__obj as *mut ProfileNode)).m_position_ticks)
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ProfileNode {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<3>(rt::literal(b"id\0")),
            &raw const (*this).m_id,
        );
        ContainerSerializer::add_field_unique_ptr::<CallFrame, ProtocolTypeTraits<CallFrame>>(
            serializer,
            make_span::<10>(rt::literal(b"callFrame\0")),
            (*this).m_call_frame,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<9>(rt::literal(b"hitCount\0")),
            &raw const (*this).m_hit_count,
        );
        ContainerSerializer::add_field_unique_ptr::<VectorI32Allocator, ProtocolTypeTraitsVector<VectorI32Allocator>>(
            serializer,
            make_span::<9>(rt::literal(b"children\0")),
            (*this).m_children,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"deoptReason\0")),
            &raw const (*this).m_deopt_reason,
        );
        ContainerSerializer::add_field_unique_ptr::<
            VectorPositionTickInfo,
            ProtocolTypeTraitsVector<VectorPositionTickInfo>,
        >(serializer, make_span::<14>(rt::literal(b"positionTicks\0")), (*this).m_position_ticks);
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for ProfileNode {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        ProfileNode::append_serialized(this, bytes)
    }
}

impl Profile {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 5]>() / size_of::<DeserializerDescriptorField>(),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"endTime".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ProfileDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"nodes".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ProfileDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"samples".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ProfileDeserializerDescriptorClosure_4::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"startTime".as_ptr(), __size: 9, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ProfileDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"timeDeltas".as_ptr(), __size: 10, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(ProfileDeserializerDescriptorClosure_5::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, &raw mut (*(__obj as *mut Profile)).m_end_time)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrProfileNodeUniquePtrVector>::deserialize(
            __state,
            &raw mut (*(__obj as *mut Profile)).m_nodes,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrI32Vector>::deserialize_void(
            __state,
            &raw mut (*(__obj as *mut Profile)).m_samples,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, &raw mut (*(__obj as *mut Profile)).m_start_time)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ProfileDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrI32Vector>::deserialize_void(
            __state,
            &raw mut (*(__obj as *mut Profile)).m_time_deltas,
        )
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Profile {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_unique_ptr::<
            VectorProfileNodeUniquePtrAllocator,
            ProtocolTypeTraitsVector<VectorProfileNodeUniquePtrAllocator>,
        >(serializer, make_span::<6>(rt::literal(b"nodes\0")), (*this).m_nodes);
        ContainerSerializer::add_field::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<10>(rt::literal(b"startTime\0")),
            &raw const (*this).m_start_time,
        );
        ContainerSerializer::add_field::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<8>(rt::literal(b"endTime\0")),
            &raw const (*this).m_end_time,
        );
        ContainerSerializer::add_field_unique_ptr::<VectorI32Allocator, ProtocolTypeTraitsVector<VectorI32Allocator>>(
            serializer,
            make_span::<8>(rt::literal(b"samples\0")),
            (*this).m_samples,
        );
        ContainerSerializer::add_field_unique_ptr::<VectorI32Allocator, ProtocolTypeTraitsVector<VectorI32Allocator>>(
            serializer,
            make_span::<11>(rt::literal(b"timeDeltas\0")),
            (*this).m_time_deltas,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for Profile {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        Profile::append_serialized(this, bytes)
    }
}

impl PositionTickInfo {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 2]>() / size_of::<DeserializerDescriptorField>(),
            );
            POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for PositionTickInfo {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { PositionTickInfo::deserializer_descriptor() }
}

pub static POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"line".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PositionTickInfoDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"ticks".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PositionTickInfoDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PositionTickInfoDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut PositionTickInfo)).m_line)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfoDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PositionTickInfoDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut PositionTickInfo)).m_ticks)
    }
}

pub static POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static POSITION_TICK_INFO_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PositionTickInfo {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<5>(rt::literal(b"line\0")),
            &raw const (*this).m_line,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<6>(rt::literal(b"ticks\0")),
            &raw const (*this).m_ticks,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for PositionTickInfo {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        PositionTickInfo::append_serialized(this, bytes)
    }
}

impl CoverageRange {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for CoverageRange {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { CoverageRange::deserializer_descriptor() }
}

pub static COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"count".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(CoverageRangeDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"endOffset".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(CoverageRangeDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"startOffset".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(CoverageRangeDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CoverageRangeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut CoverageRange)).m_count)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CoverageRangeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut CoverageRange)).m_end_offset)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRangeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CoverageRangeDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut CoverageRange)).m_start_offset)
    }
}

pub static COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static COVERAGE_RANGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CoverageRange {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<12>(rt::literal(b"startOffset\0")),
            &raw const (*this).m_start_offset,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<10>(rt::literal(b"endOffset\0")),
            &raw const (*this).m_end_offset,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<6>(rt::literal(b"count\0")),
            &raw const (*this).m_count,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for CoverageRange {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        CoverageRange::append_serialized(this, bytes)
    }
}

impl FunctionCoverage {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for FunctionCoverage {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { FunctionCoverage::deserializer_descriptor() }
}

pub static FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"functionName".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(FunctionCoverageDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"isBlockCoverage".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(FunctionCoverageDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"ranges".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(FunctionCoverageDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl FunctionCoverageDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut FunctionCoverage)).m_function_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl FunctionCoverageDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, &raw mut (*(__obj as *mut FunctionCoverage)).m_is_block_coverage)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverageDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl FunctionCoverageDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrCoverageRangeUniquePtrVector>::deserialize_unique_ptr_vector_unique_ptr_ptr(__state, &raw mut (*(__obj as *mut FunctionCoverage)).m_ranges)
    }
}

pub static FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static FUNCTION_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl FunctionCoverage {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"functionName\0")),
            &raw const (*this).m_function_name,
        );
        ContainerSerializer::add_field_unique_ptr::<VectorCoverageRange, ProtocolTypeTraitsVector<VectorCoverageRange>>(
            serializer,
            make_span::<7>(rt::literal(b"ranges\0")),
            (*this).m_ranges,
        );
        ContainerSerializer::add_field::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<16>(rt::literal(b"isBlockCoverage\0")),
            &raw const (*this).m_is_block_coverage,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for FunctionCoverage {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        FunctionCoverage::append_serialized(this, bytes)
    }
}

impl ScriptCoverage {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"functions".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ScriptCoverageDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ScriptCoverageDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"url".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ScriptCoverageDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ScriptCoverageDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrFunctionCoverageUniquePtrVector>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ScriptCoverage)).m_functions,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ScriptCoverageDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ScriptCoverage)).m_script_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverageDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ScriptCoverageDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ScriptCoverage)).m_url)
    }
}

pub static SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SCRIPT_COVERAGE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ScriptCoverage {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_script_id,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<4>(rt::literal(b"url\0")),
            &raw const (*this).m_url,
        );
        ContainerSerializer::add_field_unique_ptr::<
            VectorFunctionCoverage,
            ProtocolTypeTraitsVector<VectorFunctionCoverage>,
        >(serializer, make_span::<10>(rt::literal(b"functions\0")), (*this).m_functions);
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for ScriptCoverage {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        ScriptCoverage::append_serialized(this, bytes)
    }
}

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn console_profile_finished(
        this: *mut Self,
        id: *const String16,
        mut location: UniquePtrLocation,
        mut profile: UniquePtrProfile,
        title: *mut optional_2<String16, OptionalMoveBaseString16>,
    ) {
        let _location = rt::guard(&raw mut location);
        let _profile = rt::guard(&raw mut profile);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<3>(rt::literal(b"id\0")),
            id,
        );
        ObjectSerializer::add_field::<UniquePtrLocation, Location, ProtocolTypeTraits<Location>>(
            serializer,
            make_span::<9>(rt::literal(b"location\0")),
            location,
        );
        ObjectSerializer::add_field::<UniquePtrProfile, Profile, ProtocolTypeTraits<Profile>>(
            serializer,
            make_span::<8>(rt::literal(b"profile\0")),
            profile,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<6>(rt::literal(b"title\0")),
            title,
        );
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Profiler.consoleProfileFinished".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn console_profile_started(
        this: *mut Self,
        id: *const String16,
        mut location: UniquePtrLocation,
        title: *mut optional_2<String16, OptionalMoveBaseString16>,
    ) {
        let _location = rt::guard(&raw mut location);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<3>(rt::literal(b"id\0")),
            id,
        );
        ObjectSerializer::add_field::<UniquePtrLocation, Location, ProtocolTypeTraits<Location>>(
            serializer,
            make_span::<9>(rt::literal(b"location\0")),
            location,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<6>(rt::literal(b"title\0")),
            title,
        );
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Profiler.consoleProfileStarted".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn precise_coverage_delta_update(
        this: *mut Self,
        timestamp: f64,
        occasion: *const String16,
        mut result: UniquePtrScriptCoverageUniquePtrVector,
    ) {
        let _result = rt::guard(&raw mut result);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<10>(rt::literal(b"timestamp\0")),
            &raw const timestamp,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"occasion\0")),
            occasion,
        );
        ObjectSerializer::add_field::<
            UniquePtrScriptCoverageUniquePtrVector,
            VectorScriptCoverage,
            ProtocolTypeTraitsVector<VectorScriptCoverage>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Profiler.preciseCoverageDeltaUpdate".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn flush(this: *mut Self) {
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).flush_protocol_notifications)(
            (*this).frontend_channel,
        );
    }

    pub unsafe fn send_raw_notification(this: *mut Self, mut notification: UniquePtrSerializable) {
        let _notification = rt::guard(&raw mut notification);
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(UniquePtrSerializable::new_move(&raw mut notification)),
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
        (*this).base.vptr = &raw const DOMAIN_DISPATCHER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_backend = backend;
    }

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

impl Console::Construct<Backend> for DomainDispatcherImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) {
        DomainDispatcherImpl::construct(this, frontend_channel, backend)
    }
}

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8, *const u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        *COMMAND_BY_NAME_COMMANDS.p() = CommandByNameClosure::call(&CommandByNameClosure { _empty: 0 });
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value::<rt::MemberFn>(
        *COMMAND_BY_NAME_COMMANDS.p(),
        command_name,
        rt::zeroed!(rt::MemberFn),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandByNameClosure {
    pub _empty: u8,
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<*mut VectorU8SpanPairAllocatorMember> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByNameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut VectorU8SpanPairAllocatorMember {
        let commands =
            rt::operator_new(size_of::<VectorU8SpanPairAllocatorMember>()) as *mut VectorU8SpanPairAllocatorMember;
        VectorU8SpanPairAllocatorMember::construct_from_initializer_list_initializer_list_4(
            commands,
            initializer_list::<PairU8SpanMember> {
                __begin: &[
                    PairU8SpanMember::with_u1_2(
                        span_from(c"disable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"enable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"getBestEffortCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::get_best_effort_coverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"setSamplingInterval".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::set_sampling_interval
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"start".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::start as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"startPreciseCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::start_precise_coverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"stop".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::stop as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"stopPreciseCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::stop_precise_coverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"takePreciseCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::take_precise_coverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                ] as *const [PairU8SpanMember; 9] as *const PairU8SpanMember,
                __size: 9,
            },
        );
        commands
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        let handler = command_by_name(command_name);
        if !handler.is_some() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
        true
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::disable(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::enable(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn get_best_effort_coverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(UniquePtrScriptCoverageUniquePtrVector, out_result = UniquePtrScriptCoverageUniquePtrVector::new());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::get_best_effort_coverage(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            &raw mut out_result,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    UniquePtrScriptCoverageUniquePtrVector,
                    VectorScriptCoverage,
                    ProtocolTypeTraitsVector<VectorScriptCoverage>,
                >(serializer, make_span::<7>(rt::literal(b"result\0")), out_result);
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSamplingIntervalParams {
    pub interval: i32,
}

impl SetSamplingIntervalParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for SetSamplingIntervalParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        SetSamplingIntervalParams::deserializer_descriptor()
    }
}

pub static SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"interval".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SetSamplingIntervalParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetSamplingIntervalParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetSamplingIntervalParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut SetSamplingIntervalParams)).interval)
    }
}

pub static SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_SAMPLING_INTERVAL_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_sampling_interval(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetSamplingIntervalParams);
        if !DeserializableProtocolObject::<SetSamplingIntervalParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::set_sampling_interval(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            params.interval,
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn start(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::start(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartPreciseCoverageParams {
    pub call_count: optional<bool>,
    pub detailed: optional<bool>,
    pub allow_triggered_updates: optional<bool>,
}

impl StartPreciseCoverageParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            call_count: optional::<bool>::new_bool(),
            detailed: optional::<bool>::new_bool(),
            allow_triggered_updates: optional::<bool>::new_bool(),
        }
    }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for StartPreciseCoverageParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        StartPreciseCoverageParams::deserializer_descriptor()
    }
}

pub static START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"allowTriggeredUpdates".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(StartPreciseCoverageParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"callCount".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(StartPreciseCoverageParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"detailed".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(StartPreciseCoverageParamsDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartPreciseCoverageParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StartPreciseCoverageParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartPreciseCoverageParams)).allow_triggered_updates,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartPreciseCoverageParams)).call_count,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartPreciseCoverageParams)).detailed,
        )
    }
}

pub static START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static START_PRECISE_COVERAGE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn start_precise_coverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = StartPreciseCoverageParams::new();
        if !DeserializableProtocolObject::<StartPreciseCoverageParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_timestamp = 0.0f64;
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::start_precise_coverage(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            params.call_count,
            params.detailed,
            params.allow_triggered_updates,
            &raw mut out_timestamp,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
                    serializer,
                    make_span::<10>(rt::literal(b"timestamp\0")),
                    &raw const out_timestamp,
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }

    pub unsafe fn stop(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(UniquePtrProfile, out_profile = UniquePtrProfile::new());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::stop(response, (*this).m_backend as *mut V8ProfilerAgentImpl, &raw mut out_profile);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<UniquePtrProfile, Profile, ProtocolTypeTraits<Profile>>(
                    serializer,
                    make_span::<8>(rt::literal(b"profile\0")),
                    out_profile,
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }

    pub unsafe fn stop_precise_coverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::stop_precise_coverage(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn take_precise_coverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(UniquePtrScriptCoverageUniquePtrVector, out_result = UniquePtrScriptCoverageUniquePtrVector::new());
        let mut out_timestamp = 0.0f64;
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::take_precise_coverage(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            &raw mut out_result,
            &raw mut out_timestamp,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    UniquePtrScriptCoverageUniquePtrVector,
                    VectorScriptCoverage,
                    ProtocolTypeTraitsVector<VectorScriptCoverage>,
                >(serializer, make_span::<7>(rt::literal(b"result\0")), out_result);
                ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
                    serializer,
                    make_span::<10>(rt::literal(b"timestamp\0")),
                    &raw const out_timestamp,
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> *const VectorU8SpanPairAllocatorU8 {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        *SORTED_REDIRECTS_REDIRECTS.p() = SortedRedirectsClosure::call(&SortedRedirectsClosure { _empty: 0 });
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortedRedirectsClosure {
    pub _empty: u8,
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<*mut VectorU8SpanPairAllocatorU8> = rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SortedRedirectsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut VectorU8SpanPairAllocatorU8 {
        let redirects = rt::new_at(
            rt::operator_new(size_of::<VectorU8SpanPairAllocatorU8>()) as *mut VectorU8SpanPairAllocatorU8,
            VectorU8SpanPairAllocatorU8::new(),
        );
        redirects
    }
}

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        rt::scoped!(
            UniquePtrDomainDispatcherImpl_4,
            dispatcher =
                make_unique_frontend_channel::<Backend, DomainDispatcherImpl>(UberDispatcher::channel(uber), backend)
        );
        UberDispatcher::wire_backend(
            uber,
            span_from(c"Profiler".as_ptr()),
            sorted_redirects(),
            UniquePtrDomainDispatcher::from_unique_ptr::<UniquePtrDomainDispatcherImpl_4, DomainDispatcherImpl>(
                &raw mut dispatcher,
            ),
        );
    }
}
