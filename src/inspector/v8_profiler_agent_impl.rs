// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-profiler-agent-impl.cc, src/inspector/v8-profiler-agent-impl.h

use crate::gen_::src::inspector::protocol::Debugger::{
    Location, Location_LocationBuilder_0, Location_LocationBuilder_2, Location_LocationBuilder_6,
};
use crate::gen_::src::inspector::protocol::Profiler::{
    Backend, CoverageRange, CoverageRange_CoverageRangeBuilder_0, CoverageRange_CoverageRangeBuilder_14,
    CoverageRange_CoverageRangeBuilder_2, CoverageRange_CoverageRangeBuilder_6, Frontend, FunctionCoverage,
    FunctionCoverage_FunctionCoverageBuilder_0, FunctionCoverage_FunctionCoverageBuilder_14,
    FunctionCoverage_FunctionCoverageBuilder_2, FunctionCoverage_FunctionCoverageBuilder_6, PositionTickInfo,
    PositionTickInfo_PositionTickInfoBuilder_0, PositionTickInfo_PositionTickInfoBuilder_2,
    PositionTickInfo_PositionTickInfoBuilder_6, Profile, ProfileNode, ProfileNode_ProfileNodeBuilder_0,
    ProfileNode_ProfileNodeBuilder_4, ProfileNode_ProfileNodeBuilder_6, Profile_ProfileBuilder_0,
    Profile_ProfileBuilder_14, Profile_ProfileBuilder_2, Profile_ProfileBuilder_6, ScriptCoverage,
    ScriptCoverage_ScriptCoverageBuilder_0, ScriptCoverage_ScriptCoverageBuilder_14,
    ScriptCoverage_ScriptCoverageBuilder_2, ScriptCoverage_ScriptCoverageBuilder_6,
};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    CallFrame, CallFrame_CallFrameBuilder_0, CallFrame_CallFrameBuilder_14, CallFrame_CallFrameBuilder_2,
    CallFrame_CallFrameBuilder_30, CallFrame_CallFrameBuilder_6, CallFrame_CallFrameBuilder_62,
};
use crate::imports::strcmp;
use crate::include::v8_inspector::{StringBuffer, StringBuffer_vtable, V8InspectorClient_vtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_String_, MaybeLocal_Context, MaybeLocal_String_, v8_Local_Script_dacc5,
};
use crate::include::v8_primitive::String_;
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileNode, CpuProfiler, CpuProfilingOptions, cpu_profile_source, kDebugNaming, kLazyLogging,
    kLeafNodeLineNumbers,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::atomicops::Relaxed_AtomicIncrement_i32;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_ProfileDescriptor_ptr;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, make_unique_06bc, make_unique_0dfa, make_unique_64bf, make_unique_712d,
    make_unique_vector_i32_0, make_unique_vector_unique_ptr_ProfileNode_0, unique_ptr_61b4, unique_ptr_CoverageRange,
    unique_ptr_DiscardedSamplesDelegate, unique_ptr_FunctionCoverage, unique_ptr_Location, unique_ptr_Profile,
    unique_ptr_ProfileNode, unique_ptr_ScriptCoverage, unique_ptr_StringBuffer, unique_ptr_d8fe, unique_ptr_vector_i32,
    unique_ptr_vector_unique_ptr_CoverageRange, unique_ptr_vector_unique_ptr_ProfileNode,
    unique_ptr_vector_unique_ptr_ScriptCoverage,
};
use crate::src::copies::lib::__optional::optional::{optional_String16, optional_bool};
use crate::src::copies::lib::__vector::vector::{
    vector_LineTick, vector_ProfileDescriptor, vector_i32, vector_unique_ptr_CoverageRange,
    vector_unique_ptr_FunctionCoverage, vector_unique_ptr_PositionTickInfo, vector_unique_ptr_ProfileNode,
    vector_unique_ptr_ScriptCoverage,
};
use crate::src::debug::debug_interface::{Coverage, Coverage_BlockData, Coverage_FunctionData, Coverage_ScriptData, Script};
use crate::src::debug::interface_types::{CoverageMode, coverage_mode};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{toProtocolString, toString16, toStringView, toV8String};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;

pub static samplingInterval: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"samplingInterval"));

pub static userInitiatedProfiling: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"userInitiatedProfiling"));

pub static profilerEnabled: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"profilerEnabled"));

pub static preciseCoverageStarted: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"preciseCoverageStarted"));

pub static preciseCoverageCallCount: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"preciseCoverageCallCount"));

pub static preciseCoverageDetailed: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"preciseCoverageDetailed"));

pub static preciseCoverageAllowTriggeredUpdates: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"preciseCoverageAllowTriggeredUpdates"));

pub unsafe fn resourceNameToUrl(ret: *mut String16, inspector: *mut V8InspectorImpl, v8Name: Local_String_) {
    let mut name = rt::room!(String16);
    toProtocolString(&raw mut name, V8InspectorImpl::isolate(inspector), v8Name);
    let _name = rt::guard(&raw mut name);
    if inspector.is_null() {
        String16::v8_inspector_ctor_String16_ref_63135(ret, &raw mut name);
        return;
    }
    let this_1 = V8InspectorImpl::client(inspector);
    let mut url: unique_ptr_StringBuffer = ((**(this_1 as *const *const V8InspectorClient_vtable)).resourceNameToUrl)(
        this_1,
        &toStringView(&raw const name),
    );
    let _url = rt::guard(&raw mut url);
    if url.to_bool() {
        let this_2 = url.op_arrow() as *const StringBuffer;
        toString16(ret, &((**(this_2 as *const *const StringBuffer_vtable)).string)(this_2));
    } else {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const name);
    }
}

pub unsafe fn buildInspectorObjectForPositionTicks(node: *const CpuProfileNode) -> unique_ptr_61b4 {
    let lineCount = CpuProfileNode::GetHitLineCount(node);
    if lineCount == 0 {
        return unique_ptr_61b4::new_2989(std::ptr::null_mut::<rt::c_void>());
    }
    let mut array = make_unique_0dfa();
    let _array = rt::guard(&raw mut array);
    let mut entries = rt::room!(vector_LineTick);
    vector_LineTick::ctor(&raw mut entries, lineCount as usize);
    let _entries = rt::guard(&raw mut entries);
    if CpuProfileNode::GetLineTicks(node, vector_LineTick::op_index(&raw mut entries, 0), lineCount) {
        for i in 0..lineCount {
            let mut line = PositionTickInfo_PositionTickInfoBuilder_6::build(
                PositionTickInfo_PositionTickInfoBuilder_2::setTicks(
                    PositionTickInfo_PositionTickInfoBuilder_0::setLine(
                        &mut rt::scoped(PositionTickInfo::create()).0,
                        (*vector_LineTick::op_index(&raw mut entries, i as usize)).line,
                    ),
                    (*vector_LineTick::op_index(&raw mut entries, i as usize)).hit_count as i32,
                ),
            );
            let _line = rt::guard(&raw mut line);
            vector_unique_ptr_PositionTickInfo::emplace_back_unique_ptr_PositionTickInfo(
                array.op_arrow(),
                &raw mut line,
            );
        }
    }
    _array.forget();
    array
}

pub unsafe fn buildInspectorObjectFor(
    inspector: *mut V8InspectorImpl,
    node: *const CpuProfileNode,
) -> unique_ptr_ProfileNode {
    let isolate = V8InspectorImpl::isolate(inspector);
    let _handleScope = rt::scoped(HandleScope::new(isolate));
    let mut callFrame: __Cr_unique_ptr_CallFrame_2b440 = {
        rt::temp!(t_4, CallFrame_CallFrameBuilder_0);
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        *t_4.p() = CallFrame::create();
        CallFrame_CallFrameBuilder_62::build(CallFrame_CallFrameBuilder_30::setColumnNumber(
            CallFrame_CallFrameBuilder_14::setLineNumber(
                CallFrame_CallFrameBuilder_6::setUrl(
                    CallFrame_CallFrameBuilder_2::setScriptId(
                        CallFrame_CallFrameBuilder_0::setFunctionName(t_4.live(), {
                            toProtocolString(t_1.p(), isolate, CpuProfileNode::GetFunctionName(node));
                            t_1.live()
                        }),
                        {
                            String16::fromInteger(t_2.p(), CpuProfileNode::GetScriptId(node));
                            t_2.live()
                        },
                    ),
                    {
                        resourceNameToUrl(t_3.p(), inspector, CpuProfileNode::GetScriptResourceName(node));
                        t_3.live()
                    },
                ),
                CpuProfileNode::GetLineNumber(node).wrapping_sub(1),
            ),
            CpuProfileNode::GetColumnNumber(node).wrapping_sub(1),
        ))
    };
    let _callFrame = rt::guard(&raw mut callFrame);
    let mut result = ProfileNode_ProfileNodeBuilder_6::build(ProfileNode_ProfileNodeBuilder_4::setId(
        ProfileNode_ProfileNodeBuilder_4::setHitCount(
            ProfileNode_ProfileNodeBuilder_0::setCallFrame(
                &mut rt::scoped(ProfileNode::create()).0,
                __Cr_unique_ptr_CallFrame_2b440::new(&raw mut callFrame),
            ),
            CpuProfileNode::GetHitCount(node) as i32,
        ),
        CpuProfileNode::GetNodeId(node) as i32,
    ));
    let _result = rt::guard(&raw mut result);
    let childrenCount = CpuProfileNode::GetChildrenCount(node);
    if childrenCount != 0 {
        let mut children = make_unique_vector_i32_0();
        let _children = rt::guard(&raw mut children);
        for i in 0..childrenCount {
            vector_i32::emplace_back_u32(
                children.op_arrow(),
                &mut CpuProfileNode::GetNodeId(CpuProfileNode::GetChild(node, i)),
            );
        }
        ProfileNode::setChildren(result.op_arrow(), unique_ptr_vector_i32::new(&raw mut children));
    }
    let deoptReason = CpuProfileNode::GetBailoutReason(node);
    if !deoptReason.is_null() && *deoptReason.add(0) != 0 && strcmp(deoptReason, c"no reason".as_ptr()) != 0 {
        {
            rt::temp!(t_5, String16);
            ProfileNode::setDeoptReason(result.op_arrow(), {
                String16::ctor_i8_ptr(t_5.p(), deoptReason);
                t_5.live()
            });
        }
    }
    let mut positionTicks = buildInspectorObjectForPositionTicks(node);
    let _positionTicks = rt::guard(&raw mut positionTicks);
    if positionTicks.to_bool() {
        ProfileNode::setPositionTicks(result.op_arrow(), unique_ptr_61b4::new(&raw mut positionTicks));
    }
    _result.forget();
    result
}

pub unsafe fn buildInspectorObjectForSamples(v8profile: *mut CpuProfile) -> unique_ptr_vector_i32 {
    let mut array = make_unique_vector_i32_0();
    let _array = rt::guard(&raw mut array);
    let count = CpuProfile::GetSamplesCount(v8profile);
    for i in 0..count {
        vector_i32::emplace_back_u32(
            array.op_arrow(),
            &mut CpuProfileNode::GetNodeId(CpuProfile::GetSample(v8profile, i)),
        );
    }
    _array.forget();
    array
}

pub unsafe fn buildInspectorObjectForTimestamps(v8profile: *mut CpuProfile) -> unique_ptr_vector_i32 {
    let mut array = make_unique_vector_i32_0();
    let _array = rt::guard(&raw mut array);
    let count = CpuProfile::GetSamplesCount(v8profile);
    let mut lastTime = CpuProfile::GetStartTime(v8profile) as usize;
    for i in 0..count {
        let ts = CpuProfile::GetSampleTimestamp(v8profile, i) as usize;
        vector_i32::emplace_back_i32(array.op_arrow(), &mut (ts.wrapping_sub(lastTime) as i32));
        lastTime = ts;
    }
    _array.forget();
    array
}

pub unsafe fn flattenNodesTree(
    inspector: *mut V8InspectorImpl,
    node: *const CpuProfileNode,
    list: *mut vector_unique_ptr_ProfileNode,
) {
    vector_unique_ptr_ProfileNode::emplace_back_unique_ptr_ProfileNode(
        list,
        &mut rt::scoped(buildInspectorObjectFor(inspector, node)).0,
    );
    let childrenCount = CpuProfileNode::GetChildrenCount(node);
    for i in 0..childrenCount {
        flattenNodesTree(inspector, CpuProfileNode::GetChild(node, i), list);
    }
}

pub unsafe fn createCPUProfile(inspector: *mut V8InspectorImpl, v8profile: *mut CpuProfile) -> unique_ptr_Profile {
    let mut nodes = make_unique_vector_unique_ptr_ProfileNode_0();
    let _nodes = rt::guard(&raw mut nodes);
    flattenNodesTree(inspector, CpuProfile::GetTopDownRoot(v8profile), nodes.get());
    Profile_ProfileBuilder_14::build(Profile_ProfileBuilder_14::setTimeDeltas(
        Profile_ProfileBuilder_14::setSamples(
            Profile_ProfileBuilder_6::setEndTime(
                Profile_ProfileBuilder_2::setStartTime(
                    Profile_ProfileBuilder_0::setNodes(
                        &mut rt::scoped(Profile::create()).0,
                        unique_ptr_vector_unique_ptr_ProfileNode::new(&raw mut nodes),
                    ),
                    CpuProfile::GetStartTime(v8profile) as f64,
                ),
                CpuProfile::GetEndTime(v8profile) as f64,
            ),
            buildInspectorObjectForSamples(v8profile),
        ),
        buildInspectorObjectForTimestamps(v8profile),
    ))
}

pub unsafe fn currentDebugLocation(inspector: *mut V8InspectorImpl) -> unique_ptr_Location {
    let mut stackTrace = V8StackTraceImpl::capture(V8InspectorImpl::debugger(inspector), 1);
    let _stackTrace = rt::guard(&raw mut stackTrace);
    if !stackTrace.to_bool() || {
        let this_1 = stackTrace.op_arrow() as *const V8StackTraceImpl;
        V8StackTraceImpl::isEmpty(this_1)
    } {
        return unique_ptr_Location::new_default_delete_Location_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    {
        rt::temp!(t_6, Location_LocationBuilder_0);
        rt::temp!(t_2, String16);
        *t_6.p() = Location::create();
        Location_LocationBuilder_6::build(Location_LocationBuilder_6::setColumnNumber(
            Location_LocationBuilder_2::setLineNumber(
                Location_LocationBuilder_0::setScriptId(t_6.live(), {
                    String16::fromInteger(t_2.p(), {
                        let this_3 = stackTrace.op_arrow() as *const V8StackTraceImpl;
                        V8StackTraceImpl::topScriptId(this_3)
                    });
                    t_2.live()
                }),
                {
                    let this_4 = stackTrace.op_arrow() as *const V8StackTraceImpl;
                    V8StackTraceImpl::topLineNumber(this_4)
                },
            ),
            {
                let this_5 = stackTrace.op_arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::topColumnNumber(this_5)
            },
        ))
    }
}

pub static s_lastProfileId: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ProfilerAgentImpl_ProfileDescriptor {
    pub m_id: String16,
    pub m_title: String16,
}

impl rt::Destroy for V8ProfilerAgentImpl_ProfileDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8ProfilerAgentImpl_ProfileDescriptor) {
        V8ProfilerAgentImpl_ProfileDescriptor::dtor(this)
    }
}

impl V8ProfilerAgentImpl_ProfileDescriptor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).m_id, &raw mut (*p1).m_id);
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).m_title, &raw mut (*p1).m_title);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_id, &raw mut (*p1).m_id);
        String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_title, &raw mut (*p1).m_title);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).m_title);
        String16::dtor(&raw mut (*this).m_id);
    }

    #[inline]
    pub unsafe fn ctor_String16_ref(this: *mut Self, id: *const String16, title: *const String16) {
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_id, id);
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_title, title);
    }
}

impl V8ProfilerAgentImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontendChannel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8ProfilerAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_session = session;
        (*this).m_isolate = V8InspectorImpl::isolate(V8InspectorSessionImpl::inspector((*this).m_session));
        (*this).m_profiler = std::ptr::null_mut::<CpuProfiler>();
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(frontendChannel);
        (*this).m_enabled = false;
        (*this).m_recordingCPUProfile = false;
        (*this).m_startedProfiles = vector_ProfileDescriptor::new();
        String16::ctor(&raw mut (*this).m_frontendInitiatedProfileId);
        (*this).m_startedProfilesCount = 0;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8ProfilerAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).m_profiler.is_null() {
            CpuProfiler::Dispose((*this).m_profiler);
        }
        String16::dtor(&raw mut (*this).m_frontendInitiatedProfileId);
        vector_ProfileDescriptor::dtor(&raw mut (*this).m_startedProfiles);
        Backend::dtor(this as *mut Backend);
    }

    pub unsafe fn consoleProfile(this: *mut Self, title: *const String16) {
        if !(*this).m_enabled {
            return;
        }
        let mut location = currentDebugLocation(V8InspectorSessionImpl::inspector((*this).m_session));
        let _location = rt::guard(&raw mut location);
        if !location.to_bool() {
            return;
        }
        let mut id = rt::room!(String16);
        Self::nextProfileId(&raw mut id, this);
        let _id = rt::guard(&raw mut id);
        {
            rt::temp!(t_1, V8ProfilerAgentImpl_ProfileDescriptor);
            V8ProfilerAgentImpl_ProfileDescriptor::ctor_String16_ref(t_1.p(), &raw const id, title);
            vector_ProfileDescriptor::push_back(&raw mut (*this).m_startedProfiles, t_1.live());
        }
        Self::startProfiling(this, &raw const id);
        {
            rt::temp!(t_2, optional_String16);
            Frontend::consoleProfileStarted(
                &raw mut (*this).m_frontend,
                &raw const id,
                currentDebugLocation(V8InspectorSessionImpl::inspector((*this).m_session)),
                {
                    optional_String16::__Cr_ctor_String16_ref_0_String16_ref_389_4c403(t_2.p(), title);
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn consoleProfileEnd(this: *mut Self, title: *const String16) {
        if !(*this).m_enabled {
            return;
        }
        let mut id = rt::room!(String16);
        String16::ctor(&raw mut id);
        let _id = rt::guard(&raw mut id);
        let mut resolvedTitle = rt::room!(String16);
        String16::ctor(&raw mut resolvedTitle);
        let _resolvedTitle = rt::guard(&raw mut resolvedTitle);
        // Take last started profile if no title was passed.
        if String16::isEmpty(title) {
            if vector_ProfileDescriptor::empty(&raw const (*this).m_startedProfiles) {
                return;
            }
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut id,
                &raw const (*vector_ProfileDescriptor::back(&raw mut (*this).m_startedProfiles)).m_id,
            );
            String16::v8_inspector_op_assign_String16_ref_1bcf5(
                &raw mut resolvedTitle,
                &raw const (*vector_ProfileDescriptor::back(&raw mut (*this).m_startedProfiles)).m_title,
            );
            vector_ProfileDescriptor::pop_back(&raw mut (*this).m_startedProfiles);
        } else {
            let mut i: usize = 0;
            while i < vector_ProfileDescriptor::size(&raw const (*this).m_startedProfiles) {
                if String16::op_eq(
                    &raw const (*vector_ProfileDescriptor::op_index(&raw mut (*this).m_startedProfiles, i)).m_title,
                    title,
                ) {
                    String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut resolvedTitle, title);
                    String16::v8_inspector_op_assign_String16_ref_1bcf5(
                        &raw mut id,
                        &raw const (*vector_ProfileDescriptor::op_index(&raw mut (*this).m_startedProfiles, i)).m_id,
                    );
                    vector_ProfileDescriptor::erase(
                        &raw mut (*this).m_startedProfiles,
                        __wrap_iter_const_ProfileDescriptor_ptr::new_ProfileDescriptor_ptr_0(
                            vector_ProfileDescriptor::begin(&raw mut (*this).m_startedProfiles).op_add(i as isize),
                        ),
                    );
                    break;
                }
                i = i.wrapping_add(1);
            }
            if String16::isEmpty(&raw const id) {
                return;
            }
        }
        let mut profile = Self::stopProfiling(this, &raw const id, true);
        let _profile = rt::guard(&raw mut profile);
        if !profile.to_bool() {
            return;
        }
        let mut location = currentDebugLocation(V8InspectorSessionImpl::inspector((*this).m_session));
        let _location = rt::guard(&raw mut location);
        if !location.to_bool() {
            return;
        }
        {
            rt::temp!(t_1, optional_String16);
            Frontend::consoleProfileFinished(
                &raw mut (*this).m_frontend,
                &raw const id,
                unique_ptr_Location::new(&raw mut location),
                unique_ptr_Profile::new(&raw mut profile),
                {
                    optional_String16::__Cr_ctor_String16_ref_0_String16_ref_389_92b0b(t_1.p(), &raw mut resolvedTitle);
                    t_1.live()
                },
            );
        }
    }

    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            (*this).m_enabled = true;
            {
                rt::temp!(t_1, String16);
                DictionaryValue::setBoolean(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_1.p(), profilerEnabled.p() as *const i8);
                        t_1.live()
                    },
                    true,
                );
            }
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_enabled {
            let mut i = vector_ProfileDescriptor::size(&raw const (*this).m_startedProfiles);
            while i > 0 {
                &mut rt::scoped(Self::stopProfiling(
                    this,
                    &raw const (*vector_ProfileDescriptor::op_index(
                        &raw mut (*this).m_startedProfiles,
                        i.wrapping_sub(1),
                    ))
                    .m_id,
                    false,
                ))
                .0 as *mut unique_ptr_Profile;
                i = i.wrapping_sub(1);
            }
            vector_ProfileDescriptor::clear(&raw mut (*this).m_startedProfiles);
            {
                rt::temp!(t_1, DispatchResponse);
                Self::stop(t_1.p(), this, std::ptr::null_mut::<unique_ptr_Profile>());
                t_1.live()
            };
            {
                rt::temp!(t_2, DispatchResponse);
                Self::stopPreciseCoverage(t_2.p(), this);
                t_2.live()
            };
            (*this).m_enabled = false;
            {
                rt::temp!(t_3, String16);
                DictionaryValue::setBoolean(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_3.p(), profilerEnabled.p() as *const i8);
                        t_3.live()
                    },
                    false,
                );
            }
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setSamplingInterval(ret: *mut DispatchResponse, this: *mut Self, interval: i32) {
        if !(*this).m_profiler.is_null() {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"Cannot change sampling interval when profiling.".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if interval <= 0 {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"Invalid sampling interval".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), samplingInterval.p() as *const i8);
                    t_3.live()
                },
                interval,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t_1, String16);
            DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), profilerEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            (*this).m_enabled = true;
            if {
                rt::temp!(t_2, String16);
                DictionaryValue::booleanProperty(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_2.p(), userInitiatedProfiling.p() as *const i8);
                        t_2.live()
                    },
                    false,
                )
            } {
                {
                    rt::temp!(t_3, DispatchResponse);
                    Self::start(t_3.p(), this);
                    t_3.live()
                };
            }
            if {
                rt::temp!(t_4, String16);
                DictionaryValue::booleanProperty(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_4.p(), preciseCoverageStarted.p() as *const i8);
                        t_4.live()
                    },
                    false,
                )
            } {
                let callCount: bool = {
                    rt::temp!(t_5, String16);
                    DictionaryValue::booleanProperty(
                        (*this).m_state,
                        {
                            String16::ctor_i8_ptr(t_5.p(), preciseCoverageCallCount.p() as *const i8);
                            t_5.live()
                        },
                        false,
                    )
                };
                let detailed: bool = {
                    rt::temp!(t_6, String16);
                    DictionaryValue::booleanProperty(
                        (*this).m_state,
                        {
                            String16::ctor_i8_ptr(t_6.p(), preciseCoverageDetailed.p() as *const i8);
                            t_6.live()
                        },
                        false,
                    )
                };
                let updatesAllowed: bool = {
                    rt::temp!(t_7, String16);
                    DictionaryValue::booleanProperty(
                        (*this).m_state,
                        {
                            String16::ctor_i8_ptr(t_7.p(), preciseCoverageAllowTriggeredUpdates.p() as *const i8);
                            t_7.live()
                        },
                        false,
                    )
                };
                let mut timestamp = 0.0f64;
                {
                    rt::temp!(t_8, DispatchResponse);
                    Self::startPreciseCoverage(
                        t_8.p(),
                        this,
                        optional_bool::__Cr_new_bool_ref_0_bool_ref_389_2c49b(callCount),
                        optional_bool::__Cr_new_bool_ref_0_bool_ref_389_2c49b(detailed),
                        optional_bool::__Cr_new_bool_ref_0_bool_ref_389_2c49b(updatesAllowed),
                        &raw mut timestamp,
                    );
                    t_8.live()
                };
            }
        }
    }

    pub unsafe fn start(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_recordingCPUProfile {
            DispatchResponse::Success(ret);
            return;
        }
        if !(*this).m_enabled {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Profiler is not enabled".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        (*this).m_recordingCPUProfile = true;
        {
            rt::temp!(t_2, String16);
            Self::nextProfileId(t_2.p(), this);
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                &raw mut (*this).m_frontendInitiatedProfileId,
                t_2.live(),
            )
        };
        Self::startProfiling(this, &raw const (*this).m_frontendInitiatedProfileId);
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), userInitiatedProfiling.p() as *const i8);
                    t_3.live()
                },
                true,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn stop(ret: *mut DispatchResponse, this: *mut Self, profile: *mut unique_ptr_Profile) {
        if !(*this).m_recordingCPUProfile {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"No recording profiles found".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        (*this).m_recordingCPUProfile = false;
        let mut cpuProfile =
            Self::stopProfiling(this, &raw const (*this).m_frontendInitiatedProfileId, !profile.is_null());
        let _cpuProfile = rt::guard(&raw mut cpuProfile);
        if !profile.is_null() {
            unique_ptr_Profile::op_assign(profile, &raw mut cpuProfile);
            if !(*profile).to_bool() {
                {
                    rt::temp!(t_2, string);
                    string::ctor_0(t_2.p(), c"Profile is not found".as_ptr(), rt::zeroed!(allocator_i8));
                    DispatchResponse::ServerError(ret, t_2.live());
                }
                return;
            }
        }
        {
            rt::temp!(t_3, String16);
            String16::ctor(t_3.p());
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                &raw mut (*this).m_frontendInitiatedProfileId,
                t_3.live(),
            )
        };
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), userInitiatedProfiling.p() as *const i8);
                    t_4.live()
                },
                false,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn startPreciseCoverage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        callCount: optional_bool,
        detailed: optional_bool,
        allowTriggeredUpdates: optional_bool,
        out_timestamp: *mut f64,
    ) {
        if !(*this).m_enabled {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Profiler is not enabled".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        *out_timestamp = TimeDelta::InSecondsF(&TimeTicks::Now().base.since_origin());
        let callCountValue = optional_bool::value_or_bool_const(&raw const callCount, &mut false);
        let detailedValue = optional_bool::value_or_bool_const(&raw const detailed, &mut false);
        let allowTriggeredUpdatesValue =
            optional_bool::value_or_bool_const(&raw const allowTriggeredUpdates, &mut false);
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), preciseCoverageStarted.p() as *const i8);
                    t_2.live()
                },
                true,
            );
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), preciseCoverageCallCount.p() as *const i8);
                    t_3.live()
                },
                callCountValue,
            );
        }
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), preciseCoverageDetailed.p() as *const i8);
                    t_4.live()
                },
                detailedValue,
            );
        }
        {
            rt::temp!(t_5, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_5.p(), preciseCoverageAllowTriggeredUpdates.p() as *const i8);
                    t_5.live()
                },
                allowTriggeredUpdatesValue,
            );
        }
        // BlockCount is a superset of PreciseCount. It includes block-granularity
        // coverage data if it exists (at the time of writing, that's the case for
        // each function recompiled after the BlockCount mode has been set); and
        // function-granularity coverage data otherwise.
        let mode: CoverageMode = if callCountValue {
            if detailedValue { coverage_mode::kBlockCount } else { coverage_mode::kPreciseCount }
        } else if detailedValue {
            coverage_mode::kBlockBinary
        } else {
            coverage_mode::kPreciseBinary
        };
        Coverage::SelectMode((*this).m_isolate, mode);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn stopPreciseCoverage(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Profiler is not enabled".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), preciseCoverageStarted.p() as *const i8);
                    t_2.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), preciseCoverageCallCount.p() as *const i8);
                    t_3.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), preciseCoverageDetailed.p() as *const i8);
                    t_4.live()
                },
                false,
            );
        }
        Coverage::SelectMode((*this).m_isolate, coverage_mode::kBestEffort);
        DispatchResponse::Success(ret);
    }
}

pub unsafe fn createCoverageRange(start: i32, end: i32, count: i32) -> unique_ptr_CoverageRange {
    CoverageRange_CoverageRangeBuilder_14::build(CoverageRange_CoverageRangeBuilder_6::setCount(
        CoverageRange_CoverageRangeBuilder_2::setEndOffset(
            CoverageRange_CoverageRangeBuilder_0::setStartOffset(&mut rt::scoped(CoverageRange::create()).0, start),
            end,
        ),
        count,
    ))
}

pub unsafe fn coverageToProtocol(
    ret: *mut DispatchResponse,
    inspector: *mut V8InspectorImpl,
    coverage: *const Coverage,
    out_result: *mut unique_ptr_vector_unique_ptr_ScriptCoverage,
) {
    let mut result = make_unique_06bc();
    let _result = rt::guard(&raw mut result);
    let isolate = V8InspectorImpl::isolate(inspector);
    let mut i: usize = 0;
    while i < Coverage::ScriptCount(coverage) {
        {
            let mut script_data = Coverage::GetScriptData(coverage, i);
            let _script_data = rt::guard(&raw mut script_data);
            let script = Coverage_ScriptData::GetScript(&raw const script_data);
            let mut functions = make_unique_64bf();
            let _functions = rt::guard(&raw mut functions);
            let mut j: usize = 0;
            while j < Coverage_ScriptData::FunctionCount(&raw const script_data) {
                {
                    let mut function_data = Coverage_ScriptData::GetFunctionData(&raw const script_data, j);
                    let _function_data = rt::guard(&raw mut function_data);
                    let mut ranges = make_unique_712d();
                    let _ranges = rt::guard(&raw mut ranges);
                    // Add function range.
                    vector_unique_ptr_CoverageRange::emplace_back_unique_ptr_CoverageRange(
                        ranges.op_arrow(),
                        &mut rt::scoped(createCoverageRange(
                            Coverage_FunctionData::StartOffset(&raw const function_data),
                            Coverage_FunctionData::EndOffset(&raw const function_data),
                            Coverage_FunctionData::Count(&raw const function_data) as i32,
                        ))
                        .0,
                    );
                    // Process inner blocks.
                    let mut k: usize = 0;
                    while k < Coverage_FunctionData::BlockCount(&raw const function_data) {
                        {
                            let mut block_data = Coverage_FunctionData::GetBlockData(&raw const function_data, k);
                            let _block_data = rt::guard(&raw mut block_data);
                            vector_unique_ptr_CoverageRange::emplace_back_unique_ptr_CoverageRange(
                                ranges.op_arrow(),
                                &mut rt::scoped(createCoverageRange(
                                    Coverage_BlockData::StartOffset(&raw const block_data),
                                    Coverage_BlockData::EndOffset(&raw const block_data),
                                    Coverage_BlockData::Count(&raw const block_data) as i32,
                                ))
                                .0,
                            );
                        }
                        k = k.wrapping_add(1);
                    }
                    {
                        rt::temp!(t_2, FunctionCoverage_FunctionCoverageBuilder_0);
                        rt::temp!(t_1, String16);
                        rt::temp!(t_3, unique_ptr_FunctionCoverage);
                        vector_unique_ptr_FunctionCoverage::emplace_back_unique_ptr_FunctionCoverage(
                            functions.op_arrow(),
                            {
                                *t_2.p() = FunctionCoverage::create();
                                *t_3.p() = FunctionCoverage_FunctionCoverageBuilder_14::build(
                                    FunctionCoverage_FunctionCoverageBuilder_6::setIsBlockCoverage(
                                        FunctionCoverage_FunctionCoverageBuilder_2::setRanges(
                                            FunctionCoverage_FunctionCoverageBuilder_0::setFunctionName(t_2.live(), {
                                                toProtocolString(
                                                    t_1.p(),
                                                    isolate,
                                                    Coverage_FunctionData::Name(&raw const function_data)
                                                        .FromMaybe_String_(Local_String_::new()),
                                                );
                                                t_1.live()
                                            }),
                                            unique_ptr_vector_unique_ptr_CoverageRange::new(&raw mut ranges),
                                        ),
                                        Coverage_FunctionData::HasBlockCoverage(&raw const function_data),
                                    ),
                                );
                                t_3.live()
                            },
                        )
                    };
                }
                j = j.wrapping_add(1);
            }
            let mut url = rt::room!(String16);
            String16::ctor(&raw mut url);
            let _url = rt::guard(&raw mut url);
            let mut name = Local_String_::new();
            if MaybeLocal_String_::ToLocal_String_(
                &Script::SourceURL(v8_Local_Script_dacc5::op_arrow(&raw const script)),
                &raw mut name,
            ) && String_::Length(Local_String_::op_arrow(&raw const name)) != 0
            {
                {
                    rt::temp!(t_4, String16);
                    toProtocolString(t_4.p(), isolate, name);
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut url, t_4.live())
                };
            } else if MaybeLocal_String_::ToLocal_String_(
                &Script::Name(v8_Local_Script_dacc5::op_arrow(&raw const script)),
                &raw mut name,
            ) && String_::Length(Local_String_::op_arrow(&raw const name)) != 0
            {
                {
                    rt::temp!(t_5, String16);
                    resourceNameToUrl(t_5.p(), inspector, name);
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut url, t_5.live())
                };
            }
            {
                rt::temp!(t_7, ScriptCoverage_ScriptCoverageBuilder_0);
                rt::temp!(t_6, String16);
                rt::temp!(t_8, unique_ptr_ScriptCoverage);
                vector_unique_ptr_ScriptCoverage::emplace_back_unique_ptr_ScriptCoverage(result.op_arrow(), {
                    *t_7.p() = ScriptCoverage::create();
                    *t_8.p() = ScriptCoverage_ScriptCoverageBuilder_14::build(
                        ScriptCoverage_ScriptCoverageBuilder_6::setFunctions(
                            ScriptCoverage_ScriptCoverageBuilder_2::setUrl(
                                ScriptCoverage_ScriptCoverageBuilder_0::setScriptId(t_7.live(), {
                                    String16::fromInteger(
                                        t_6.p(),
                                        Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)),
                                    );
                                    t_6.live()
                                }),
                                &raw const url,
                            ),
                            unique_ptr_d8fe::new(&raw mut functions),
                        ),
                    );
                    t_8.live()
                })
            };
        }
        i = i.wrapping_add(1);
    }
    unique_ptr_vector_unique_ptr_ScriptCoverage::op_assign(out_result, &raw mut result);
    DispatchResponse::Success(ret);
}

impl V8ProfilerAgentImpl {
    pub unsafe fn takePreciseCoverage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        out_result: *mut unique_ptr_vector_unique_ptr_ScriptCoverage,
        out_timestamp: *mut f64,
    ) {
        if {
            rt::temp!(t_1, String16);
            !DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), preciseCoverageStarted.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"Precise coverage has not been started.".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut coverage = Coverage::CollectPrecise((*this).m_isolate);
        let _coverage = rt::guard(&raw mut coverage);
        *out_timestamp = TimeDelta::InSecondsF(&TimeTicks::Now().base.since_origin());
        coverageToProtocol(ret, V8InspectorSessionImpl::inspector((*this).m_session), &raw const coverage, out_result);
    }

    pub unsafe fn triggerPreciseCoverageDeltaUpdate(this: *mut Self, occasion: *const String16) {
        if {
            rt::temp!(t_1, String16);
            !DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), preciseCoverageStarted.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            return;
        }
        if {
            rt::temp!(t_2, String16);
            !DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), preciseCoverageAllowTriggeredUpdates.p() as *const i8);
                    t_2.live()
                },
                false,
            )
        } {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut coverage = Coverage::CollectPrecise((*this).m_isolate);
        let _coverage = rt::guard(&raw mut coverage);
        let mut out_result = unique_ptr_vector_unique_ptr_ScriptCoverage::new_96a8();
        let _out_result = rt::guard(&raw mut out_result);
        {
            rt::temp!(t_3, DispatchResponse);
            coverageToProtocol(
                t_3.p(),
                V8InspectorSessionImpl::inspector((*this).m_session),
                &raw const coverage,
                &raw mut out_result,
            );
            t_3.live()
        };
        let now = TimeDelta::InSecondsF(&TimeTicks::Now().base.since_origin());
        Frontend::preciseCoverageDeltaUpdate(
            &raw mut (*this).m_frontend,
            now,
            occasion,
            unique_ptr_vector_unique_ptr_ScriptCoverage::new(&raw mut out_result),
        );
    }

    pub unsafe fn getBestEffortCoverage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        out_result: *mut unique_ptr_vector_unique_ptr_ScriptCoverage,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut coverage = Coverage::CollectBestEffort((*this).m_isolate);
        let _coverage = rt::guard(&raw mut coverage);
        coverageToProtocol(ret, V8InspectorSessionImpl::inspector((*this).m_session), &raw const coverage, out_result);
    }

    pub unsafe fn nextProfileId(ret: *mut String16, this: *mut Self) {
        String16::fromInteger(ret, Relaxed_AtomicIncrement_i32(s_lastProfileId.p(), 1));
    }

    pub unsafe fn startProfiling(this: *mut Self, title: *const String16) {
        let _handleScope = rt::scoped(HandleScope::new((*this).m_isolate));
        if (*this).m_startedProfilesCount == 0 {
            (*this).m_profiler = CpuProfiler::New((*this).m_isolate, kDebugNaming, kLazyLogging);
            let interval: i32 = {
                rt::temp!(t_1, String16);
                DictionaryValue::integerProperty(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_1.p(), samplingInterval.p() as *const i8);
                        t_1.live()
                    },
                    0,
                )
            };
            if interval != 0 {
                CpuProfiler::SetSamplingInterval((*this).m_profiler, interval);
            }
        }
        (*this).m_startedProfilesCount = (*this).m_startedProfilesCount.wrapping_add(1);
        let mut options = rt::room!(CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            &raw mut options,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal_Context::new(),
            cpu_profile_source::kInspector,
        );
        let _options = rt::guard(&raw mut options);
        {
            rt::temp!(t_2, CpuProfilingOptions);
            CpuProfiler::StartProfiling_CpuProfilingOptions(
                (*this).m_profiler,
                toV8String((*this).m_isolate, title),
                {
                    CpuProfilingOptions::ctor(t_2.p(), &raw mut options);
                    t_2.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new_a231(std::ptr::null_mut::<rt::c_void>()),
            )
        };
    }

    pub unsafe fn stopProfiling(this: *mut Self, title: *const String16, serialize: bool) -> unique_ptr_Profile {
        let _handleScope = rt::scoped(HandleScope::new((*this).m_isolate));
        let profile = CpuProfiler::StopProfiling((*this).m_profiler, toV8String((*this).m_isolate, title));
        let mut result = unique_ptr_Profile::new_default_delete_Profile_0();
        let _result = rt::guard(&raw mut result);
        if !profile.is_null() {
            if serialize {
                unique_ptr_Profile::op_assign(
                    &raw mut result,
                    &mut rt::scoped(createCPUProfile(V8InspectorSessionImpl::inspector((*this).m_session), profile)).0,
                );
            }
            CpuProfile::Delete(profile);
        }
        (*this).m_startedProfilesCount = (*this).m_startedProfilesCount.wrapping_sub(1);
        if (*this).m_startedProfilesCount == 0 {
            CpuProfiler::Dispose((*this).m_profiler);
            (*this).m_profiler = std::ptr::null_mut::<CpuProfiler>();
        }
        _result.forget();
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ProfilerAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_isolate: *mut Isolate,
    pub m_profiler: *mut CpuProfiler,
    pub m_state: *mut DictionaryValue,
    pub m_frontend: Frontend,
    pub m_enabled: bool,
    pub m_recordingCPUProfile: bool,
    pub m_startedProfiles: vector_ProfileDescriptor,
    pub m_frontendInitiatedProfileId: String16,
    pub m_startedProfilesCount: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ProfilerAgentImpl_vtable {
    pub destroy: unsafe fn(*mut V8ProfilerAgentImpl),
    pub delete: unsafe fn(*mut V8ProfilerAgentImpl),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub getBestEffortCoverage:
        unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl, *mut unique_ptr_vector_unique_ptr_ScriptCoverage),
    pub setSamplingInterval: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl, i32),
    pub start: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub startPreciseCoverage: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl, u16, u16, u16, *mut f64),
    pub stop: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl, *mut unique_ptr_Profile),
    pub stopPreciseCoverage: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub takePreciseCoverage: unsafe fn(
        *mut DispatchResponse,
        *mut V8ProfilerAgentImpl,
        *mut unique_ptr_vector_unique_ptr_ScriptCoverage,
        *mut f64,
    ),
}

pub static V8ProfilerAgentImpl_VTABLE: rt::Const<(rt::VTable<V8ProfilerAgentImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8ProfilerAgentImpl_vtable {
            destroy: V8ProfilerAgentImpl::dtor,
            delete: |p0| unsafe {
                V8ProfilerAgentImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            disable: V8ProfilerAgentImpl::disable,
            enable: V8ProfilerAgentImpl::enable,
            getBestEffortCoverage: V8ProfilerAgentImpl::getBestEffortCoverage,
            setSamplingInterval: V8ProfilerAgentImpl::setSamplingInterval,
            start: V8ProfilerAgentImpl::start,
            startPreciseCoverage: |p0, p1, p2, p3, p4, p5| unsafe {
                V8ProfilerAgentImpl::startPreciseCoverage(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            stop: V8ProfilerAgentImpl::stop,
            stopPreciseCoverage: V8ProfilerAgentImpl::stopPreciseCoverage,
            takePreciseCoverage: V8ProfilerAgentImpl::takePreciseCoverage,
        },
    },));
