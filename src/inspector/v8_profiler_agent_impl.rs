// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-profiler-agent-impl.cc, src/inspector/v8-profiler-agent-impl.h

use crate::gen_::src::inspector::protocol::Debugger::{Location, LocationBuilder};
use crate::gen_::src::inspector::protocol::Profiler::{
    Backend, CoverageRange, CoverageRangeBuilder, Frontend, FunctionCoverage, FunctionCoverageBuilder,
    PositionTickInfo, PositionTickInfoBuilder, Profile, ProfileBuilder, ProfileNode, ProfileNodeBuilder,
    ScriptCoverage, ScriptCoverageBuilder,
};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, CallFrameBuilder};
use crate::imports::strcmp;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::StringBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::include::v8_primitive::String;
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileNode, CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode,
    CpuProfilingNamingMode, CpuProfilingOptions, DiscardedSamplesDelegate, LineTick,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{Delete, UniquePtrI32VectorDefaultDelete, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{OptionalString16, optional};
use crate::lib::string::string;
use crate::lib::vector::{
    VectorCoverageRange, VectorFunctionCoverage, VectorPositionTickInfo, VectorProfileNode, VectorScriptCoverage,
    vector,
};
use crate::src::base::atomicops::relaxed_atomic_increment_i32;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::debug::debug_interface::{Coverage, CoverageBlockData, CoverageFunctionData, CoverageScriptData, Script};
use crate::src::debug::interface_types::CoverageMode;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_protocol_string, to_string16, to_string_view, to_v8_string};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_inspector::V8InspectorClient;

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
    pub m_recording_cpu_profile: bool,
    pub m_started_profiles: vector<ProfileDescriptor, allocator<ProfileDescriptor>>,
    pub m_frontend_initiated_profile_id: String16,
    pub m_started_profiles_count: i32,
}

impl V8ProfilerAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8ProfilerAgentImplVtable)).delete)(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ProfilerAgentImplVtable {
    pub destroy: unsafe fn(*mut V8ProfilerAgentImpl),
    pub delete: unsafe fn(*mut V8ProfilerAgentImpl),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub get_best_effort_coverage: unsafe fn(
        *mut DispatchResponse,
        *mut V8ProfilerAgentImpl,
        *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
    ),
    pub set_sampling_interval: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl, i32),
    pub start: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub start_precise_coverage: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl, u16, u16, u16, *mut f64),
    pub stop:
        unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl, *mut unique_ptr<Profile, default_delete<Profile>>),
    pub stop_precise_coverage: unsafe fn(*mut DispatchResponse, *mut V8ProfilerAgentImpl),
    pub take_precise_coverage: unsafe fn(
        *mut DispatchResponse,
        *mut V8ProfilerAgentImpl,
        *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
        *mut f64,
    ),
}

pub static V8_PROFILER_AGENT_IMPL_VTABLE: rt::Const<(rt::VTable<V8ProfilerAgentImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8ProfilerAgentImplVtable {
            destroy: V8ProfilerAgentImpl::destroy,
            delete: |p0| unsafe {
                V8ProfilerAgentImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            disable: V8ProfilerAgentImpl::disable,
            enable: V8ProfilerAgentImpl::enable,
            get_best_effort_coverage: V8ProfilerAgentImpl::get_best_effort_coverage,
            set_sampling_interval: V8ProfilerAgentImpl::set_sampling_interval,
            start: V8ProfilerAgentImpl::start,
            start_precise_coverage: |p0, p1, p2, p3, p4, p5| unsafe {
                V8ProfilerAgentImpl::start_precise_coverage(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            stop: V8ProfilerAgentImpl::stop,
            stop_precise_coverage: V8ProfilerAgentImpl::stop_precise_coverage,
            take_precise_coverage: V8ProfilerAgentImpl::take_precise_coverage,
        },
    },));

rt::forward!(V8ProfilerAgentImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub static SAMPLING_INTERVAL: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"samplingInterval"));

pub static USER_INITIATED_PROFILING: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"userInitiatedProfiling"));

pub static PROFILER_ENABLED: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"profilerEnabled"));

pub static PRECISE_COVERAGE_STARTED: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"preciseCoverageStarted"));

pub static PRECISE_COVERAGE_CALL_COUNT: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"preciseCoverageCallCount"));

pub static PRECISE_COVERAGE_DETAILED: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"preciseCoverageDetailed"));

pub static PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"preciseCoverageAllowTriggeredUpdates"));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn resource_name_to_url(ret: *mut String16, inspector: *mut V8InspectorImpl, v8_name: Local<String>) {
    rt::object!(String16, name = to_protocol_string(V8InspectorImpl::isolate(inspector), v8_name));
    if inspector.is_null() {
        *ret = String16::new_move(name);
        return;
    }
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = V8InspectorClient::dyn_resource_name_to_url(V8InspectorImpl::client(inspector), &to_string_view(name)));
    if url.to_bool() {
        to_string16(ret, &StringBuffer::string(url.arrow()));
    } else {
        *ret = String16::new_copy(name);
    }
}

pub unsafe fn build_inspector_object_for_position_ticks(
    node: *const CpuProfileNode,
) -> unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>> {
    let line_count = CpuProfileNode::get_hit_line_count(node);
    if line_count == 0 {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let mut array = make_unique::<
        VectorPositionTickInfo,
        unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>,
    >(VectorPositionTickInfo::new());
    let _array = rt::guard(&raw mut array);
    rt::scoped!(vector<LineTick, allocator<LineTick>>, entries = vector::<LineTick, allocator<LineTick>>::with_n(line_count as usize));
    if CpuProfileNode::get_line_ticks(
        node,
        vector::<LineTick, allocator<LineTick>>::index_mut(&raw mut entries, 0),
        line_count,
    ) {
        for i in 0..line_count {
            rt::scoped!(unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>, line = PositionTickInfoBuilder::<6>::build(PositionTickInfoBuilder::<2>::set_ticks(PositionTickInfoBuilder::<0>::set_line(&mut rt::scoped(PositionTickInfo::create()).0, (*vector::<LineTick, allocator<LineTick>>::index_mut(&raw mut entries, i as usize)).line), (*vector::<LineTick, allocator<LineTick>>::index_mut(&raw mut entries, i as usize)).hit_count as i32)));
            VectorPositionTickInfo::emplace_back_10::<
                *mut unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>,
            >(array.arrow(), &raw mut line);
        }
    }
    core::mem::forget(_array);
    array
}

pub unsafe fn build_inspector_object_for(
    inspector: *mut V8InspectorImpl,
    node: *const CpuProfileNode,
) -> unique_ptr<ProfileNode, default_delete<ProfileNode>> {
    let isolate = V8InspectorImpl::isolate(inspector);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<CallFrame, default_delete<CallFrame>>, call_frame = {
        rt::temp!(t, CallFrameBuilder<0>);
        rt::temp!(t_4, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        *t.p() = CallFrame::create();
        CallFrameBuilder::<62>::build(CallFrameBuilder::<30>::set_column_number(CallFrameBuilder::<14>::set_line_number(CallFrameBuilder::<6>::set_url(CallFrameBuilder::<2>::set_script_id(CallFrameBuilder::<0>::set_function_name(t.live(), {
            to_protocol_string(t_4.p(), isolate, CpuProfileNode::get_function_name(node));
            t_4.live()
        }), {
            String16::from_integer(t_2.p(), CpuProfileNode::get_script_id(node));
            t_2.live()
        }), {
            resource_name_to_url(t_3.p(), inspector, CpuProfileNode::get_script_resource_name(node));
            t_3.live()
        }), CpuProfileNode::get_line_number(node).wrapping_sub(1)), CpuProfileNode::get_column_number(node).wrapping_sub(1)))
    });
    let mut result = ProfileNodeBuilder::<6>::build(ProfileNodeBuilder::<4>::set_id(
        ProfileNodeBuilder::<4>::set_hit_count(
            ProfileNodeBuilder::<0>::set_call_frame(
                &mut rt::scoped(ProfileNode::create()).0,
                unique_ptr::<CallFrame, default_delete<CallFrame>>::new_move(&raw mut call_frame),
            ),
            CpuProfileNode::get_hit_count(node) as i32,
        ),
        CpuProfileNode::get_node_id(node) as i32,
    ));
    let _result = rt::guard(&raw mut result);
    let children_count = CpuProfileNode::get_children_count(node);
    if children_count != 0 {
        rt::scoped!(
            UniquePtrI32VectorDefaultDelete,
            children = make_unique::<vector<i32, allocator<i32>>, UniquePtrI32VectorDefaultDelete>(vector::<
                i32,
                allocator<i32>,
            >::new(
            ))
        );
        for i in 0..children_count {
            vector::<i32, allocator<i32>>::emplace_back_17(
                children.arrow(),
                CpuProfileNode::get_node_id(CpuProfileNode::get_child(node, i)),
            );
        }
        ProfileNode::set_children(result.arrow(), UniquePtrI32VectorDefaultDelete::new_move(&raw mut children));
    }
    let deopt_reason = CpuProfileNode::get_bailout_reason(node);
    if !deopt_reason.is_null() && *deopt_reason.add(0) != 0 && strcmp(deopt_reason, c"no reason".as_ptr()) != 0 {
        {
            rt::temp!(t, String16);
            ProfileNode::set_deopt_reason(result.arrow(), {
                String16::construct_from_str(t.p(), deopt_reason);
                t.live()
            });
        }
    }
    rt::scoped!(unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>, position_ticks = build_inspector_object_for_position_ticks(node));
    if position_ticks.to_bool() {
        ProfileNode::set_position_ticks(
            result.arrow(),
            unique_ptr::<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>::new_move(
                &raw mut position_ticks,
            ),
        );
    }
    core::mem::forget(_result);
    result
}

pub unsafe fn build_inspector_object_for_samples(v8profile: *mut CpuProfile) -> UniquePtrI32VectorDefaultDelete {
    let mut array = make_unique::<vector<i32, allocator<i32>>, UniquePtrI32VectorDefaultDelete>(vector::<
        i32,
        allocator<i32>,
    >::new());
    let _array = rt::guard(&raw mut array);
    let count = CpuProfile::get_samples_count(v8profile);
    for i in 0..count {
        vector::<i32, allocator<i32>>::emplace_back_17(
            array.arrow(),
            CpuProfileNode::get_node_id(CpuProfile::get_sample(v8profile, i)),
        );
    }
    core::mem::forget(_array);
    array
}

pub unsafe fn build_inspector_object_for_timestamps(v8profile: *mut CpuProfile) -> UniquePtrI32VectorDefaultDelete {
    let mut array = make_unique::<vector<i32, allocator<i32>>, UniquePtrI32VectorDefaultDelete>(vector::<
        i32,
        allocator<i32>,
    >::new());
    let _array = rt::guard(&raw mut array);
    let count = CpuProfile::get_samples_count(v8profile);
    let mut last_time = CpuProfile::get_start_time(v8profile) as usize;
    for i in 0..count {
        let ts = CpuProfile::get_sample_timestamp(v8profile, i) as usize;
        vector::<i32, allocator<i32>>::emplace_back_13(array.arrow(), ts.wrapping_sub(last_time) as i32);
        last_time = ts;
    }
    core::mem::forget(_array);
    array
}

pub unsafe fn flatten_nodes_tree(
    inspector: *mut V8InspectorImpl,
    node: *const CpuProfileNode,
    list: *mut VectorProfileNode,
) {
    VectorProfileNode::emplace_back_10::<*mut unique_ptr<ProfileNode, default_delete<ProfileNode>>>(
        list,
        &mut rt::scoped(build_inspector_object_for(inspector, node)).0,
    );
    let children_count = CpuProfileNode::get_children_count(node);
    for i in 0..children_count {
        flatten_nodes_tree(inspector, CpuProfileNode::get_child(node, i), list);
    }
}

pub unsafe fn create_cpu_profile(
    inspector: *mut V8InspectorImpl,
    v8profile: *mut CpuProfile,
) -> unique_ptr<Profile, default_delete<Profile>> {
    rt::scoped!(unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>, nodes = make_unique::<VectorProfileNode, unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>>(VectorProfileNode::new()));
    flatten_nodes_tree(inspector, CpuProfile::get_top_down_root(v8profile), nodes.get());
    ProfileBuilder::<14>::build(ProfileBuilder::<14>::set_time_deltas(
        ProfileBuilder::<14>::set_samples(
            ProfileBuilder::<6>::set_end_time(
                ProfileBuilder::<2>::set_start_time(
                    ProfileBuilder::<0>::set_nodes(
                        &mut rt::scoped(Profile::create()).0,
                        unique_ptr::<VectorProfileNode, default_delete<VectorProfileNode>>::new_move(&raw mut nodes),
                    ),
                    CpuProfile::get_start_time(v8profile) as f64,
                ),
                CpuProfile::get_end_time(v8profile) as f64,
            ),
            build_inspector_object_for_samples(v8profile),
        ),
        build_inspector_object_for_timestamps(v8profile),
    ))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn current_debug_location(
    inspector: *mut V8InspectorImpl,
) -> unique_ptr<Location, default_delete<Location>> {
    rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace = V8StackTraceImpl::capture(V8InspectorImpl::debugger(inspector), 1));
    if !stack_trace.to_bool() || V8StackTraceImpl::is_empty(stack_trace.arrow()) {
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    {
        rt::temp!(t, LocationBuilder<0>);
        rt::temp!(t_2, String16);
        *t.p() = Location::create();
        LocationBuilder::<6>::build(LocationBuilder::<6>::set_column_number(
            LocationBuilder::<2>::set_line_number(
                LocationBuilder::<0>::set_script_id(t.live(), {
                    String16::from_integer(t_2.p(), V8StackTraceImpl::top_script_id(stack_trace.arrow()));
                    t_2.live()
                }),
                V8StackTraceImpl::top_line_number(stack_trace.arrow()),
            ),
            V8StackTraceImpl::top_column_number(stack_trace.arrow()),
        ))
    }
}

pub static S_LAST_PROFILE_ID: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileDescriptor {
    pub m_id: String16,
    pub m_title: String16,
}

impl ProfileDescriptor {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            m_id: String16::new_move(&raw mut (*other).m_id),
            m_title: String16::new_move(&raw mut (*other).m_title),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        String16::assign_move(&raw mut (*this).m_id, &raw mut (*other).m_id);
        String16::assign_move(&raw mut (*this).m_title, &raw mut (*other).m_title);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_title);
        String16::destroy(&raw mut (*this).m_id);
    }
}

rt::forward!(ProfileDescriptor as NewWithZone<*mut ProfileDescriptor, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ProfileDescriptor as AssignMove<*mut ProfileDescriptor, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(ProfileDescriptor as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ProfileDescriptor {
    #[inline]
    pub unsafe fn new(id: *const String16, title: *const String16) -> Self {
        Self { m_id: String16::new_copy(id), m_title: String16::new_copy(title) }
    }
}

impl rt::Destroy for ProfileDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileDescriptor) { ProfileDescriptor::destroy(this) }
}

impl V8ProfilerAgentImpl {
    pub unsafe fn construct(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontend_channel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = rt::table!(V8_PROFILER_AGENT_IMPL_VTABLE);
        (*this).m_session = session;
        (*this).m_isolate = V8InspectorImpl::isolate(V8InspectorSessionImpl::inspector((*this).m_session));
        (*this).m_profiler = std::ptr::null_mut::<CpuProfiler>();
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(frontend_channel);
        (*this).m_enabled = false;
        (*this).m_recording_cpu_profile = false;
        (*this).m_started_profiles = vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::new();
        (*this).m_frontend_initiated_profile_id = String16::new();
        (*this).m_started_profiles_count = 0;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(V8_PROFILER_AGENT_IMPL_VTABLE);
        if !(*this).m_profiler.is_null() {
            CpuProfiler::dispose((*this).m_profiler);
        }
        String16::destroy(&raw mut (*this).m_frontend_initiated_profile_id);
        vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::destroy_2(&raw mut (*this).m_started_profiles);
        Backend::destroy(this as *mut Backend);
    }

    pub unsafe fn console_profile(this: *mut Self, title: *const String16) {
        if !(*this).m_enabled {
            return;
        }
        rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = current_debug_location(V8InspectorSessionImpl::inspector((*this).m_session)));
        if !location.to_bool() {
            return;
        }
        rt::object!(String16, id = Self::next_profile_id(this));
        vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::push_back_move_6(
            &raw mut (*this).m_started_profiles,
            &mut rt::scoped(ProfileDescriptor::new(id, title)).0,
        );
        Self::start_profiling(this, id);
        Frontend::console_profile_started(
            &raw mut (*this).m_frontend,
            id,
            current_debug_location(V8InspectorSessionImpl::inspector((*this).m_session)),
            &mut rt::scoped(OptionalString16::from_v_3(title)).0,
        );
    }

    pub unsafe fn console_profile_end(this: *mut Self, title: *const String16) {
        if !(*this).m_enabled {
            return;
        }
        rt::scoped!(String16, id = String16::new());
        rt::scoped!(String16, resolved_title = String16::new());
        // Take last started profile if no title was passed.
        if String16::is_empty(title) {
            if vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::empty(&raw const (*this).m_started_profiles) {
                return;
            }
            String16::assign(
                &raw mut id,
                &raw const (*vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::back_mut(
                    &raw mut (*this).m_started_profiles,
                ))
                .m_id,
            );
            String16::assign(
                &raw mut resolved_title,
                &raw const (*vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::back_mut(
                    &raw mut (*this).m_started_profiles,
                ))
                .m_title,
            );
            vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::pop_back_2(&raw mut (*this).m_started_profiles);
        } else {
            let mut i: usize = 0;
            while i < vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::size(
                &raw const (*this).m_started_profiles,
            ) {
                if String16::eq(
                    &raw const (*vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::index_mut(
                        &raw mut (*this).m_started_profiles,
                        i,
                    ))
                    .m_title,
                    title,
                ) {
                    String16::assign(&raw mut resolved_title, title);
                    String16::assign(
                        &raw mut id,
                        &raw const (*vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::index_mut(
                            &raw mut (*this).m_started_profiles,
                            i,
                        ))
                        .m_id,
                    );
                    vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::erase(
                        &raw mut (*this).m_started_profiles,
                        __wrap_iter::<*const ProfileDescriptor>::from_ptr(
                            vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::begin_mut(
                                &raw mut (*this).m_started_profiles,
                            )
                            .add(i as isize),
                        ),
                    );
                    break;
                }
                i += 1;
            }
            if String16::is_empty(&raw const id) {
                return;
            }
        }
        rt::scoped!(unique_ptr<Profile, default_delete<Profile>>, profile = Self::stop_profiling(this, &raw const id, true));
        if !profile.to_bool() {
            return;
        }
        rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = current_debug_location(V8InspectorSessionImpl::inspector((*this).m_session)));
        if !location.to_bool() {
            return;
        }
        Frontend::console_profile_finished(
            &raw mut (*this).m_frontend,
            &raw const id,
            unique_ptr::<Location, default_delete<Location>>::new_move(&raw mut location),
            unique_ptr::<Profile, default_delete<Profile>>::new_move(&raw mut profile),
            &mut rt::scoped(OptionalString16::from_v_ref(&raw mut resolved_title)).0,
        );
    }

    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            (*this).m_enabled = true;
            {
                rt::temp!(t, String16);
                DictionaryValue::set_boolean(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), PROFILER_ENABLED.p() as *const i8);
                        t.live()
                    },
                    true,
                );
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_enabled {
            let mut i =
                vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::size(&raw const (*this).m_started_profiles);
            while i > 0 {
                &mut rt::scoped(Self::stop_profiling(
                    this,
                    &raw const (*vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::index_mut(
                        &raw mut (*this).m_started_profiles,
                        i - 1,
                    ))
                    .m_id,
                    false,
                ))
                .0 as *mut unique_ptr<Profile, default_delete<Profile>>;
                i -= 1;
            }
            vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::clear_2(&raw mut (*this).m_started_profiles);
            {
                rt::temp!(t, DispatchResponse);
                Self::stop(t.p(), this, std::ptr::null_mut::<unique_ptr<Profile, default_delete<Profile>>>());
                t.live();
            }
            {
                rt::temp!(t, DispatchResponse);
                Self::stop_precise_coverage(t.p(), this);
                t.live();
            }
            (*this).m_enabled = false;
            {
                rt::temp!(t, String16);
                DictionaryValue::set_boolean(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), PROFILER_ENABLED.p() as *const i8);
                        t.live()
                    },
                    false,
                );
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_sampling_interval(ret: *mut DispatchResponse, this: *mut Self, interval: i32) {
        if !(*this).m_profiler.is_null() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Cannot change sampling interval when profiling.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        if interval <= 0 {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Invalid sampling interval".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SAMPLING_INTERVAL.p() as *const i8);
                    t.live()
                },
                interval,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t, String16);
            DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PROFILER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            (*this).m_enabled = true;
            if {
                rt::temp!(t, String16);
                DictionaryValue::boolean_property(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), USER_INITIATED_PROFILING.p() as *const i8);
                        t.live()
                    },
                    false,
                )
            } {
                {
                    rt::temp!(t, DispatchResponse);
                    Self::start(t.p(), this);
                    t.live();
                }
            }
            if {
                rt::temp!(t, String16);
                DictionaryValue::boolean_property(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), PRECISE_COVERAGE_STARTED.p() as *const i8);
                        t.live()
                    },
                    false,
                )
            } {
                let call_count: bool = {
                    rt::temp!(t, String16);
                    DictionaryValue::boolean_property(
                        (*this).m_state,
                        {
                            String16::construct_from_str(t.p(), PRECISE_COVERAGE_CALL_COUNT.p() as *const i8);
                            t.live()
                        },
                        false,
                    )
                };
                let detailed: bool = {
                    rt::temp!(t, String16);
                    DictionaryValue::boolean_property(
                        (*this).m_state,
                        {
                            String16::construct_from_str(t.p(), PRECISE_COVERAGE_DETAILED.p() as *const i8);
                            t.live()
                        },
                        false,
                    )
                };
                let updates_allowed: bool = {
                    rt::temp!(t, String16);
                    DictionaryValue::boolean_property(
                        (*this).m_state,
                        {
                            String16::construct_from_str(
                                t.p(),
                                PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES.p() as *const i8,
                            );
                            t.live()
                        },
                        false,
                    )
                };
                let mut timestamp = 0.0f64;
                {
                    rt::temp!(t, DispatchResponse);
                    Self::start_precise_coverage(
                        t.p(),
                        this,
                        optional::<bool>::from_v_ref(call_count),
                        optional::<bool>::from_v_ref(detailed),
                        optional::<bool>::from_v_ref(updates_allowed),
                        &raw mut timestamp,
                    );
                    t.live();
                }
            }
        }
    }

    pub unsafe fn start(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_recording_cpu_profile {
            DispatchResponse::success(ret);
            return;
        }
        if !(*this).m_enabled {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Profiler is not enabled".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        (*this).m_recording_cpu_profile = true;
        {
            rt::temp!(t, String16);
            Self::next_profile_id(t.p(), this);
            String16::assign_move(&raw mut (*this).m_frontend_initiated_profile_id, t.live());
        }
        Self::start_profiling(this, &raw const (*this).m_frontend_initiated_profile_id);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), USER_INITIATED_PROFILING.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop(
        ret: *mut DispatchResponse,
        this: *mut Self,
        profile: *mut unique_ptr<Profile, default_delete<Profile>>,
    ) {
        if !(*this).m_recording_cpu_profile {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"No recording profiles found".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        (*this).m_recording_cpu_profile = false;
        rt::scoped!(unique_ptr<Profile, default_delete<Profile>>, cpu_profile = Self::stop_profiling(this, &raw const (*this).m_frontend_initiated_profile_id, !profile.is_null()));
        if !profile.is_null() {
            unique_ptr::<Profile, default_delete<Profile>>::assign_move::<(), (), ()>(profile, &raw mut cpu_profile);
            if !(*profile).to_bool() {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(c"Profile is not found".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                return;
            }
        }
        String16::assign_move(&raw mut (*this).m_frontend_initiated_profile_id, &mut rt::scoped(String16::new()).0);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), USER_INITIATED_PROFILING.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn start_precise_coverage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        call_count: optional<bool>,
        detailed: optional<bool>,
        allow_triggered_updates: optional<bool>,
        out_timestamp: *mut f64,
    ) {
        if !(*this).m_enabled {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Profiler is not enabled".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        *out_timestamp = TimeDelta::in_seconds_f(&TimeTicks::now().base.since_origin());
        let call_count_value = optional::<bool>::value_or(&raw const call_count, &mut false);
        let detailed_value = optional::<bool>::value_or(&raw const detailed, &mut false);
        let allow_triggered_updates_value = optional::<bool>::value_or(&raw const allow_triggered_updates, &mut false);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_STARTED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_CALL_COUNT.p() as *const i8);
                    t.live()
                },
                call_count_value,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_DETAILED.p() as *const i8);
                    t.live()
                },
                detailed_value,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES.p() as *const i8);
                    t.live()
                },
                allow_triggered_updates_value,
            );
        }
        // block_count is a superset of PreciseCount. It includes block-granularity
        // coverage data if it exists (at the time of writing, that's the case for
        // each function recompiled after the block_count mode has been set); and
        // function-granularity coverage data otherwise.
        let mode: CoverageMode = if call_count_value {
            if detailed_value { CoverageMode::BlockCount } else { CoverageMode::PreciseCount }
        } else if detailed_value {
            CoverageMode::BlockBinary
        } else {
            CoverageMode::PreciseBinary
        };
        Coverage::select_mode((*this).m_isolate, mode);
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop_precise_coverage(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Profiler is not enabled".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_STARTED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_CALL_COUNT.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_DETAILED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        Coverage::select_mode((*this).m_isolate, CoverageMode::BestEffort);
        DispatchResponse::success(ret);
    }
}

pub unsafe fn create_coverage_range(
    start: i32,
    end: i32,
    count: i32,
) -> unique_ptr<CoverageRange, default_delete<CoverageRange>> {
    CoverageRangeBuilder::<14>::build(CoverageRangeBuilder::<6>::set_count(
        CoverageRangeBuilder::<2>::set_end_offset(
            CoverageRangeBuilder::<0>::set_start_offset(&mut rt::scoped(CoverageRange::create()).0, start),
            end,
        ),
        count,
    ))
}

pub unsafe fn coverage_to_protocol(
    ret: *mut DispatchResponse,
    inspector: *mut V8InspectorImpl,
    coverage: *const Coverage,
    out_result: *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
) {
    rt::scoped!(unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>, result = make_unique::<VectorScriptCoverage, unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>>(VectorScriptCoverage::new()));
    let isolate = V8InspectorImpl::isolate(inspector);
    let mut i: usize = 0;
    while i < Coverage::script_count(coverage) {
        {
            rt::scoped!(CoverageScriptData, script_data = Coverage::get_script_data(coverage, i));
            let script = CoverageScriptData::get_script(&raw const script_data);
            rt::scoped!(unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>, functions = make_unique::<VectorFunctionCoverage, unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>>(VectorFunctionCoverage::new()));
            let mut j: usize = 0;
            while j < CoverageScriptData::function_count(&raw const script_data) {
                {
                    rt::scoped!(
                        CoverageFunctionData,
                        function_data = CoverageScriptData::get_function_data(&raw const script_data, j)
                    );
                    rt::scoped!(unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>, ranges = make_unique::<VectorCoverageRange, unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>>(VectorCoverageRange::new()));
                    // Add function range.
                    VectorCoverageRange::emplace_back_10::<*mut unique_ptr<CoverageRange, default_delete<CoverageRange>>>(
                        ranges.arrow(),
                        &mut rt::scoped(create_coverage_range(
                            CoverageFunctionData::start_offset(&raw const function_data),
                            CoverageFunctionData::end_offset(&raw const function_data),
                            CoverageFunctionData::count(&raw const function_data) as i32,
                        ))
                        .0,
                    );
                    // Process inner blocks.
                    let mut k: usize = 0;
                    while k < CoverageFunctionData::block_count(&raw const function_data) {
                        {
                            rt::scoped!(
                                CoverageBlockData,
                                block_data = CoverageFunctionData::get_block_data(&raw const function_data, k)
                            );
                            VectorCoverageRange::emplace_back_10::<
                                *mut unique_ptr<CoverageRange, default_delete<CoverageRange>>,
                            >(
                                ranges.arrow(),
                                &mut rt::scoped(create_coverage_range(
                                    CoverageBlockData::start_offset(&raw const block_data),
                                    CoverageBlockData::end_offset(&raw const block_data),
                                    CoverageBlockData::count(&raw const block_data) as i32,
                                ))
                                .0,
                            );
                        }
                        k += 1;
                    }
                    {
                        rt::temp!(t, FunctionCoverageBuilder<0>);
                        rt::temp!(t_2, String16);
                        rt::temp!(t_3, unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>);
                        VectorFunctionCoverage::emplace_back_10::<
                            *mut unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>,
                        >(functions.arrow(), {
                            *t.p() = FunctionCoverage::create();
                            *t_3.p() = FunctionCoverageBuilder::<14>::build(FunctionCoverageBuilder::<6>::set_is_block_coverage(FunctionCoverageBuilder::<2>::set_ranges(FunctionCoverageBuilder::<0>::set_function_name(t.live(), {
                                to_protocol_string(t_2.p(), isolate, CoverageFunctionData::name(&raw const function_data).from_maybe(Local::<String>::new()));
                                t_2.live()
                            }), unique_ptr::<VectorCoverageRange, default_delete<VectorCoverageRange>>::new_move(&raw mut ranges)), CoverageFunctionData::has_block_coverage(&raw const function_data)));
                            t_3.live()
                        });
                    }
                }
                j += 1;
            }
            rt::scoped!(String16, url = String16::new());
            let mut name = Local::<String>::new();
            if MaybeLocal::<String>::to_local(
                &Script::source_url(Local::<Script>::arrow(&raw const script)),
                &raw mut name,
            ) && String::length(Local::<String>::arrow(&raw const name)) != 0
            {
                {
                    rt::temp!(t, String16);
                    to_protocol_string(t.p(), isolate, name);
                    String16::assign_move(&raw mut url, t.live());
                }
            } else if MaybeLocal::<String>::to_local(
                &Script::name(Local::<Script>::arrow(&raw const script)),
                &raw mut name,
            ) && String::length(Local::<String>::arrow(&raw const name)) != 0
            {
                {
                    rt::temp!(t, String16);
                    resource_name_to_url(t.p(), inspector, name);
                    String16::assign_move(&raw mut url, t.live());
                }
            }
            {
                rt::temp!(t, ScriptCoverageBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>);
                VectorScriptCoverage::emplace_back_10::<*mut unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>(
                    result.arrow(),
                    {
                        *t.p() = ScriptCoverage::create();
                        *t_3.p() = ScriptCoverageBuilder::<14>::build(ScriptCoverageBuilder::<6>::set_functions(
                            ScriptCoverageBuilder::<2>::set_url(
                                ScriptCoverageBuilder::<0>::set_script_id(t.live(), {
                                    String16::from_integer(
                                        t_2.p(),
                                        Script::id(Local::<Script>::arrow(&raw const script)),
                                    );
                                    t_2.live()
                                }),
                                &raw const url,
                            ),
                            unique_ptr::<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>::new_move(
                                &raw mut functions,
                            ),
                        ));
                        t_3.live()
                    },
                );
            }
        }
        i += 1;
    }
    unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::assign_move_vector(
        out_result,
        &raw mut result,
    );
    DispatchResponse::success(ret);
}

impl V8ProfilerAgentImpl {
    pub unsafe fn take_precise_coverage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        out_result: *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
        out_timestamp: *mut f64,
    ) {
        if {
            rt::temp!(t, String16);
            !DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_STARTED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Precise coverage has not been started.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_precise((*this).m_isolate));
        *out_timestamp = TimeDelta::in_seconds_f(&TimeTicks::now().base.since_origin());
        coverage_to_protocol(
            ret,
            V8InspectorSessionImpl::inspector((*this).m_session),
            &raw const coverage,
            out_result,
        );
    }

    pub unsafe fn trigger_precise_coverage_delta_update(this: *mut Self, occasion: *const String16) {
        if {
            rt::temp!(t, String16);
            !DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_STARTED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        if {
            rt::temp!(t, String16);
            !DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_precise((*this).m_isolate));
        rt::scoped!(unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>, out_result = unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::new());
        {
            rt::temp!(t, DispatchResponse);
            coverage_to_protocol(
                t.p(),
                V8InspectorSessionImpl::inspector((*this).m_session),
                &raw const coverage,
                &raw mut out_result,
            );
            t.live();
        }
        let now = TimeDelta::in_seconds_f(&TimeTicks::now().base.since_origin());
        Frontend::precise_coverage_delta_update(
            &raw mut (*this).m_frontend,
            now,
            occasion,
            unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::new_move(&raw mut out_result),
        );
    }

    pub unsafe fn get_best_effort_coverage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        out_result: *mut unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_best_effort((*this).m_isolate));
        coverage_to_protocol(
            ret,
            V8InspectorSessionImpl::inspector((*this).m_session),
            &raw const coverage,
            out_result,
        );
    }

    pub unsafe fn next_profile_id(ret: *mut String16, this: *mut Self) {
        String16::from_integer(ret, relaxed_atomic_increment_i32(S_LAST_PROFILE_ID.p(), 1));
    }

    pub unsafe fn start_profiling(this: *mut Self, title: *const String16) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        if (*this).m_started_profiles_count == 0 {
            (*this).m_profiler = CpuProfiler::make(
                (*this).m_isolate,
                CpuProfilingNamingMode::DebugNaming,
                CpuProfilingLoggingMode::LazyLogging,
            );
            let interval: i32 = {
                rt::temp!(t, String16);
                DictionaryValue::integer_property(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), SAMPLING_INTERVAL.p() as *const i8);
                        t.live()
                    },
                    0,
                )
            };
            if interval != 0 {
                CpuProfiler::set_sampling_interval((*this).m_profiler, interval);
            }
        }
        (*this).m_started_profiles_count = (*this).m_started_profiles_count.wrapping_add(1);
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                /* sampling_interval_us */ 0,
                MaybeLocal::<Context>::new(),
                CpuProfileSource::Inspector
            )
        );
        {
            rt::temp!(t, CpuProfilingOptions);
            CpuProfiler::start_profiling_cpu_profiling_options(
                (*this).m_profiler,
                to_v8_string((*this).m_isolate, title),
                {
                    CpuProfilingOptions::construct_move(t.p(), options);
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }

    pub unsafe fn stop_profiling(
        this: *mut Self,
        title: *const String16,
        serialize: bool,
    ) -> unique_ptr<Profile, default_delete<Profile>> {
        let _handle_scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let profile = CpuProfiler::stop_profiling((*this).m_profiler, to_v8_string((*this).m_isolate, title));
        let mut result = unique_ptr::<Profile, default_delete<Profile>>::new();
        let _result = rt::guard(&raw mut result);
        if !profile.is_null() {
            if serialize {
                unique_ptr::<Profile, default_delete<Profile>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(create_cpu_profile(V8InspectorSessionImpl::inspector((*this).m_session), profile))
                        .0,
                );
            }
            CpuProfile::delete(profile);
        }
        (*this).m_started_profiles_count = (*this).m_started_profiles_count.wrapping_sub(1);
        if (*this).m_started_profiles_count == 0 {
            CpuProfiler::dispose((*this).m_profiler);
            (*this).m_profiler = std::ptr::null_mut::<CpuProfiler>();
        }
        core::mem::forget(_result);
        result
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_profiler_agent_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
