// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-profiler-agent-impl.cc, src/inspector/v8-profiler-agent-impl.h

use std::ptr;
use crate::gen_::src::inspector::protocol::Debugger::{Location, LocationBuilder};
use crate::gen_::src::inspector::protocol::Profiler::{
    Backend, CoverageRange, Frontend, FunctionCoverage, FunctionCoverageBuilder, PositionTickInfo, Profile,
    ProfileNode, ScriptCoverage, ScriptCoverageBuilder,
};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, CallFrameBuilder};
use crate::imports::strcmp;
use crate::include::v8_inspector::StringBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_primitive::String;
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileNode, CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode,
    CpuProfilingNamingMode, CpuProfilingOptions, LineTick,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrI32VectorDefaultDelete, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{OptionalString16, optional_2};
use crate::lib::string::string;
use crate::lib::vector::{
    VectorCoverageRange, VectorFunctionCoverage, VectorPositionTickInfo, VectorProfileNode, VectorScriptCoverage,
    vector,
};
use crate::src::base::atomicops::relaxed_atomic_increment_i32;
use crate::src::base::platform::time::TimeTicks;
use crate::src::debug::debug_interface::{Coverage, CoverageBlockData, CoverageFunctionData, CoverageScriptData};
use crate::src::debug::interface_types::CoverageMode;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_protocol_string, to_string16, to_string_view, to_v8_string};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ProfilerAgentImpl {
    pub base: Backend,
    pub m_session: Ptr<V8InspectorSessionImpl>,
    pub m_isolate: Ptr<Isolate>,
    pub m_profiler: Ptr<CpuProfiler>,
    pub m_state: Ptr<DictionaryValue>,
    pub m_frontend: Frontend,
    pub m_enabled: bool,
    pub m_recording_cpu_profile: bool,
    pub m_started_profiles: vector<ProfileDescriptor, allocator<ProfileDescriptor>>,
    pub m_frontend_initiated_profile_id: String16,
    pub m_started_profiles_count: i32,
}

rt::derives!(V8ProfilerAgentImpl, base: Backend);

impl V8ProfilerAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8ProfilerAgentImplVtable>>()).delete)(self.p().raw()) }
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
        type_info: ptr::null(),
        slots: V8ProfilerAgentImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            disable: |p0, p1| unsafe { (*p1).disable(Ptr::new(p0)) },
            enable: |p0, p1| unsafe { (*p1).enable(Ptr::new(p0)) },
            get_best_effort_coverage: |p0, p1, p2| unsafe {
                (*p1).get_best_effort_coverage(Ptr::new(p0), Ptr::new(p2))
            },
            set_sampling_interval: |p0, p1, p2| unsafe { (*p1).set_sampling_interval(Ptr::new(p0), p2) },
            start: |p0, p1| unsafe { (*p1).start(Ptr::new(p0)) },
            start_precise_coverage: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).start_precise_coverage(
                    Ptr::new(p0),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    Ptr::new(p5),
                )
            },
            stop: |p0, p1, p2| unsafe { (*p1).stop(Ptr::new(p0), Ptr::new(p2)) },
            stop_precise_coverage: |p0, p1| unsafe { (*p1).stop_precise_coverage(Ptr::new(p0)) },
            take_precise_coverage: |p0, p1, p2, p3| unsafe {
                (*p1).take_precise_coverage(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
        },
    },));

pub static SAMPLING_INTERVAL: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"samplingInterval"));

pub static USER_INITIATED_PROFILING: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"userInitiatedProfiling"));

pub static PROFILER_ENABLED: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"profilerEnabled"));

pub static PRECISE_COVERAGE_STARTED: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"preciseCoverageStarted"));

pub static PRECISE_COVERAGE_CALL_COUNT: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"preciseCoverageCallCount"));

pub static PRECISE_COVERAGE_DETAILED: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"preciseCoverageDetailed"));

pub static PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"preciseCoverageAllowTriggeredUpdates"));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn resource_name_to_url(ret: Ptr<String16>, inspector: Ptr<V8InspectorImpl>, v8_name: Local<String>) {
    rt::object!(String16, name = to_protocol_string(inspector.isolate(), v8_name));
    if inspector.is_null() {
        *ret.m() = String16::new_move(name);
        return;
    }
    rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = inspector.client().dyn_resource_name_to_url(Ptr::to(&mut to_string_view(name))));
    if url.to_bool() {
        to_string16(ret, Ptr::to(&mut url.string()));
    } else {
        *ret.m() = String16::new_copy(name);
    }
}

pub unsafe fn build_inspector_object_for_position_ticks(
    node: Ptr<CpuProfileNode>,
) -> unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>> {
    let line_count = node.get_hit_line_count();
    if line_count == 0 {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    let mut array = make_unique::<_, unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>>(
        VectorPositionTickInfo::new(),
    );
    let _array = rt::guard(array.p());
    rt::scoped!(vector<LineTick, allocator<LineTick>>, entries = vector::<LineTick, allocator<LineTick>>::with_n(line_count as usize));
    if node.get_line_ticks(entries.index_mut(0), line_count) {
        for i in 0..line_count {
            rt::scoped!(unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>, line = Ptr::to(&mut rt::scoped(PositionTickInfo::create()).0).set_line(entries.index_mut(i as usize).line).set_ticks(entries.index_mut(i as usize).hit_count as i32).build());
            array.emplace_back_with_arg::<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>, _>(line.p());
        }
    }
    core::mem::forget(_array);
    array
}

pub unsafe fn build_inspector_object_for(
    inspector: Ptr<V8InspectorImpl>,
    node: Ptr<CpuProfileNode>,
) -> unique_ptr<ProfileNode, default_delete<ProfileNode>> {
    let isolate = inspector.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<CallFrame, default_delete<CallFrame>>, call_frame = {
        rt::scoped!(CallFrameBuilder<0>, t = CallFrame::create());
        rt::temp!(t_4, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        t.set_function_name({
            to_protocol_string(t_4.p(), isolate, node.get_function_name());
            t_4.live()
        }).set_script_id({
            String16::from_integer(t_2.p(), node.get_script_id());
            t_2.live()
        }).set_url({
            resource_name_to_url(t_3.p(), inspector, node.get_script_resource_name());
            t_3.live()
        }).set_line_number(node.get_line_number().wrapping_sub(1)).set_column_number(node.get_column_number().wrapping_sub(1)).build()
    });
    let mut result = Ptr::to(&mut rt::scoped(ProfileNode::create()).0)
        .set_call_frame(unique_ptr::new_move(call_frame.p()))
        .set_hit_count(node.get_hit_count() as i32)
        .set_id(node.get_node_id() as i32)
        .build();
    let _result = rt::guard(result.p());
    let children_count = node.get_children_count();
    if children_count != 0 {
        rt::scoped!(
            UniquePtrI32VectorDefaultDelete,
            children = make_unique::<_, UniquePtrI32VectorDefaultDelete>(vector::<i32, allocator<i32>>::new())
        );
        for i in 0..children_count {
            children.arrow().emplace_back_with_arg::<u32, _>(node.get_child(i).get_node_id());
        }
        result.set_children(UniquePtrI32VectorDefaultDelete::new_move(children.p()));
    }
    let deopt_reason = node.get_bailout_reason();
    if !deopt_reason.is_null() && *deopt_reason.add(0) != 0 && strcmp(deopt_reason.raw(), c"no reason".as_ptr()) != 0 {
        rt::temp!(t, String16);
        result.set_deopt_reason({
            t.p().construct_from_str(deopt_reason);
            t.live()
        });
    }
    rt::scoped!(unique_ptr<VectorPositionTickInfo, default_delete<VectorPositionTickInfo>>, position_ticks = build_inspector_object_for_position_ticks(node));
    if position_ticks.to_bool() {
        result.set_position_ticks(unique_ptr::new_move(position_ticks.p()));
    }
    core::mem::forget(_result);
    result
}

pub unsafe fn build_inspector_object_for_samples(v8profile: Ptr<CpuProfile>) -> UniquePtrI32VectorDefaultDelete {
    let mut array = make_unique::<_, UniquePtrI32VectorDefaultDelete>(vector::<i32, allocator<i32>>::new());
    let _array = rt::guard(array.p());
    let count = v8profile.get_samples_count();
    for i in 0..count {
        array.arrow().emplace_back_with_arg::<u32, _>(v8profile.get_sample(i).get_node_id());
    }
    core::mem::forget(_array);
    array
}

pub unsafe fn build_inspector_object_for_timestamps(v8profile: Ptr<CpuProfile>) -> UniquePtrI32VectorDefaultDelete {
    let mut array = make_unique::<_, UniquePtrI32VectorDefaultDelete>(vector::<i32, allocator<i32>>::new());
    let _array = rt::guard(array.p());
    let count = v8profile.get_samples_count();
    let mut last_time = v8profile.get_start_time() as usize;
    for i in 0..count {
        let ts = v8profile.get_sample_timestamp(i) as usize;
        array.arrow().emplace_back_with_arg::<i32, _>(ts.wrapping_sub(last_time) as i32);
        last_time = ts;
    }
    core::mem::forget(_array);
    array
}

pub unsafe fn flatten_nodes_tree(
    inspector: Ptr<V8InspectorImpl>,
    node: Ptr<CpuProfileNode>,
    list: Ptr<VectorProfileNode>,
) {
    list.emplace_back_with_arg::<unique_ptr<ProfileNode, default_delete<ProfileNode>>, Ptr<unique_ptr<ProfileNode, default_delete<ProfileNode>>>>(Ptr::to(&mut rt::scoped(build_inspector_object_for(inspector, node)).0));
    let children_count = node.get_children_count();
    for i in 0..children_count {
        flatten_nodes_tree(inspector, node.get_child(i), list);
    }
}

pub unsafe fn create_cpu_profile(
    inspector: Ptr<V8InspectorImpl>,
    v8profile: Ptr<CpuProfile>,
) -> unique_ptr<Profile, default_delete<Profile>> {
    rt::scoped!(unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>, nodes = make_unique::<_, unique_ptr<VectorProfileNode, default_delete<VectorProfileNode>>>(VectorProfileNode::new()));
    flatten_nodes_tree(inspector, v8profile.get_top_down_root(), nodes.get());
    Ptr::to(&mut rt::scoped(Profile::create()).0)
        .set_nodes(unique_ptr::new_move(nodes.p()))
        .set_start_time(v8profile.get_start_time() as f64)
        .set_end_time(v8profile.get_end_time() as f64)
        .set_samples(build_inspector_object_for_samples(v8profile))
        .set_time_deltas(build_inspector_object_for_timestamps(v8profile))
        .build()
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn current_debug_location(
    inspector: Ptr<V8InspectorImpl>,
) -> unique_ptr<Location, default_delete<Location>> {
    rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace = V8StackTraceImpl::capture(inspector.debugger(), 1));
    if !stack_trace.to_bool() || stack_trace.is_empty() {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    rt::scoped!(LocationBuilder<0>, t = Location::create());
    rt::temp!(t_2, String16);
    t.set_script_id({
        String16::from_integer(t_2.p(), stack_trace.top_script_id());
        t_2.live()
    })
    .set_line_number(stack_trace.top_line_number())
    .set_column_number(stack_trace.top_column_number())
    .build()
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { m_id: String16::new_move(other.m_id.p()), m_title: String16::new_move(other.m_title.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m_id.assign_move(other.m_id.p());
        self.m_title.assign_move(other.m_title.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_title.destroy();
        self.m_id.destroy();
    }
}

rt::forward!(ProfileDescriptor as NewWithZone<Ptr<ProfileDescriptor>, false, (), (), (), false>: new(other: Ptr<ProfileDescriptor>) -> Self = Self::new_move);

impl ProfileDescriptor {
    #[inline]
    pub unsafe fn new(id: Ptr<String16>, title: Ptr<String16>) -> Self {
        Self { m_id: String16::new_copy(id), m_title: String16::new_copy(title) }
    }
}

impl rt::Destroy for ProfileDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileDescriptor) { ProfileDescriptor::destroy(&*this) }
}

impl V8ProfilerAgentImpl {
    pub unsafe fn construct(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        frontend_channel: Ptr<FrontendChannel>,
        state: Ptr<DictionaryValue>,
    ) {
        *self.p().cast::<Backend>().m() = Backend::new();
        self.m().vptr = Ptr::new(rt::table!(V8_PROFILER_AGENT_IMPL_VTABLE));
        self.m().m_session = session;
        self.m().m_isolate = self.m_session.inspector().isolate();
        self.m().m_profiler = Ptr::null();
        self.m().m_state = state;
        self.m().m_frontend = Frontend::new(frontend_channel);
        self.m().m_enabled = false;
        self.m().m_recording_cpu_profile = false;
        self.m().m_started_profiles = vector::<ProfileDescriptor, allocator<ProfileDescriptor>>::new();
        self.m().m_frontend_initiated_profile_id = String16::new();
        self.m().m_started_profiles_count = 0;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_PROFILER_AGENT_IMPL_VTABLE));
        if !self.m_profiler.is_null() {
            self.m_profiler.dispose();
        }
        self.m_frontend_initiated_profile_id.destroy();
        self.m_started_profiles.destroy_2();
        Backend::destroy(self);
    }

    pub unsafe fn console_profile(&self, title: Ptr<String16>) {
        if !self.m_enabled {
            return;
        }
        rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = current_debug_location(self.m_session.inspector()));
        if !location.to_bool() {
            return;
        }
        rt::object!(String16, id = self.next_profile_id());
        self.m_started_profiles.push_back_move_2(Ptr::to(&mut rt::scoped(ProfileDescriptor::new(id, title)).0));
        self.start_profiling(id);
        self.m_frontend.console_profile_started(
            id,
            current_debug_location(self.m_session.inspector()),
            Ptr::to(&mut rt::scoped(OptionalString16::from_value_2(title)).0),
        );
    }

    pub unsafe fn console_profile_end(&self, title: Ptr<String16>) {
        if !self.m_enabled {
            return;
        }
        rt::scoped!(String16, id = String16::new());
        rt::scoped!(String16, resolved_title = String16::new());
        // Take last started profile if no title was passed.
        if title.is_empty() {
            if self.m_started_profiles.empty() {
                return;
            }
            id.assign(self.m_started_profiles.back_mut().m_id.p());
            resolved_title.assign(self.m_started_profiles.back_mut().m_title.p());
            self.m_started_profiles.pop_back_2();
        } else {
            let mut i: usize = 0;
            while i < self.m_started_profiles.size() {
                if self.m_started_profiles.index_mut(i).m_title.eq(title) {
                    resolved_title.assign(title);
                    id.assign(self.m_started_profiles.index_mut(i).m_id.p());
                    self.m_started_profiles
                        .erase(__wrap_iter::from_ptr(self.m_started_profiles.begin_mut().add(i as isize)));
                    break;
                }
                i += 1;
            }
            if id.is_empty() {
                return;
            }
        }
        rt::scoped!(unique_ptr<Profile, default_delete<Profile>>, profile = self.stop_profiling(id.p(), true));
        if !profile.to_bool() {
            return;
        }
        rt::scoped!(unique_ptr<Location, default_delete<Location>>, location = current_debug_location(self.m_session.inspector()));
        if !location.to_bool() {
            return;
        }
        self.m_frontend.console_profile_finished(
            id.p(),
            unique_ptr::new_move(location.p()),
            unique_ptr::new_move(profile.p()),
            Ptr::to(&mut rt::scoped(OptionalString16::from_value_2(resolved_title.p())).0),
        );
    }

    pub unsafe fn enable(&self, ret: Ptr<DispatchResponse>) {
        if !self.m_enabled {
            self.m().m_enabled = true;
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PROFILER_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(&self, ret: Ptr<DispatchResponse>) {
        if self.m_enabled {
            let mut i = self.m_started_profiles.size();
            while i > 0 {
                Ptr::to(
                    &mut rt::scoped(self.stop_profiling(self.m_started_profiles.index_mut(i - 1).m_id.p(), false)).0,
                );
                i -= 1;
            }
            self.m_started_profiles.clear_2();
            {
                rt::temp!(t, DispatchResponse);
                self.stop(t.p(), Ptr::null());
                t.live();
            }
            {
                rt::temp!(t, DispatchResponse);
                self.stop_precise_coverage(t.p());
                t.live();
            }
            rt::dcheck!(self.m_profiler.is_null());
            self.m().m_enabled = false;
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PROFILER_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_sampling_interval(&self, ret: Ptr<DispatchResponse>, interval: i32) {
        if !self.m_profiler.is_null() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot change sampling interval when profiling.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if interval <= 0 {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid sampling interval".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_integer(
                {
                    t.p().construct_from_str(SAMPLING_INTERVAL.p().cast());
                    t.live()
                },
                interval,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn restore(&self) {
        rt::dcheck!(!self.m_enabled);
        if {
            rt::temp!(t, String16);
            self.m_state.boolean_property(
                {
                    t.p().construct_from_str(PROFILER_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            self.m().m_enabled = true;
            rt::dcheck!(self.m_profiler.is_null());
            if {
                rt::temp!(t, String16);
                self.m_state.boolean_property(
                    {
                        t.p().construct_from_str(USER_INITIATED_PROFILING.p().cast());
                        t.live()
                    },
                    false,
                )
            } {
                rt::temp!(t, DispatchResponse);
                self.start(t.p());
                t.live();
            }
            if {
                rt::temp!(t, String16);
                self.m_state.boolean_property(
                    {
                        t.p().construct_from_str(PRECISE_COVERAGE_STARTED.p().cast());
                        t.live()
                    },
                    false,
                )
            } {
                let call_count: bool = {
                    rt::temp!(t, String16);
                    self.m_state.boolean_property(
                        {
                            t.p().construct_from_str(PRECISE_COVERAGE_CALL_COUNT.p().cast());
                            t.live()
                        },
                        false,
                    )
                };
                let detailed: bool = {
                    rt::temp!(t, String16);
                    self.m_state.boolean_property(
                        {
                            t.p().construct_from_str(PRECISE_COVERAGE_DETAILED.p().cast());
                            t.live()
                        },
                        false,
                    )
                };
                let updates_allowed: bool = {
                    rt::temp!(t, String16);
                    self.m_state.boolean_property(
                        {
                            t.p().construct_from_str(PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES.p().cast());
                            t.live()
                        },
                        false,
                    )
                };
                let mut timestamp = 0.0f64;
                rt::temp!(t, DispatchResponse);
                self.start_precise_coverage(
                    t.p(),
                    optional_2::from_value_2(call_count),
                    optional_2::from_value_2(detailed),
                    optional_2::from_value_2(updates_allowed),
                    timestamp.p(),
                );
                t.live();
            }
        }
    }

    pub unsafe fn start(&self, ret: Ptr<DispatchResponse>) {
        if self.m_recording_cpu_profile {
            DispatchResponse::success(ret);
            return;
        }
        if !self.m_enabled {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Profiler is not enabled".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        self.m().m_recording_cpu_profile = true;
        {
            rt::object!(String16, t = self.next_profile_id());
            self.m_frontend_initiated_profile_id.assign_move(t);
        }
        self.start_profiling(self.m_frontend_initiated_profile_id.p());
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(USER_INITIATED_PROFILING.p().cast());
                    t.live()
                },
                true,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop(&self, ret: Ptr<DispatchResponse>, profile: Ptr<unique_ptr<Profile, default_delete<Profile>>>) {
        if !self.m_recording_cpu_profile {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"No recording profiles found".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
            );
            return;
        }
        self.m().m_recording_cpu_profile = false;
        rt::scoped!(unique_ptr<Profile, default_delete<Profile>>, cpu_profile = self.stop_profiling(self.m_frontend_initiated_profile_id.p(), !profile.is_null()));
        if !profile.is_null() {
            profile.assign_move::<(), (), ()>(cpu_profile.p());
            if !profile.to_bool() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"Profile is not found".p(), rt::zeroed!(allocator<i8>))).0,
                    ),
                );
                return;
            }
        }
        self.m_frontend_initiated_profile_id.assign_move(Ptr::to(&mut rt::scoped(String16::new()).0));
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(USER_INITIATED_PROFILING.p().cast());
                    t.live()
                },
                false,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn start_precise_coverage(
        &self,
        ret: Ptr<DispatchResponse>,
        call_count: optional_2<bool>,
        detailed: optional_2<bool>,
        allow_triggered_updates: optional_2<bool>,
        out_timestamp: Ptr<f64>,
    ) {
        if !self.m_enabled {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Profiler is not enabled".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        *out_timestamp.m() = TimeTicks::now().since_origin().in_seconds_f();
        let call_count_value = call_count.value_or(Ptr::to(&mut false));
        let detailed_value = detailed.value_or(Ptr::to(&mut false));
        let allow_triggered_updates_value = allow_triggered_updates.value_or(Ptr::to(&mut false));
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_STARTED.p().cast());
                    t.live()
                },
                true,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_CALL_COUNT.p().cast());
                    t.live()
                },
                call_count_value,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_DETAILED.p().cast());
                    t.live()
                },
                detailed_value,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES.p().cast());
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
        Coverage::select_mode(self.m_isolate, mode);
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop_precise_coverage(&self, ret: Ptr<DispatchResponse>) {
        if !self.m_enabled {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Profiler is not enabled".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_STARTED.p().cast());
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_CALL_COUNT.p().cast());
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_DETAILED.p().cast());
                    t.live()
                },
                false,
            );
        }
        Coverage::select_mode(self.m_isolate, CoverageMode::BestEffort);
        DispatchResponse::success(ret);
    }
}

pub unsafe fn create_coverage_range(
    start: i32,
    end: i32,
    count: i32,
) -> unique_ptr<CoverageRange, default_delete<CoverageRange>> {
    Ptr::to(&mut rt::scoped(CoverageRange::create()).0)
        .set_start_offset(start)
        .set_end_offset(end)
        .set_count(count)
        .build()
}

pub unsafe fn coverage_to_protocol(
    ret: Ptr<DispatchResponse>,
    inspector: Ptr<V8InspectorImpl>,
    coverage: Ptr<Coverage>,
    out_result: Ptr<unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>>,
) {
    rt::scoped!(unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>, result = make_unique::<_, unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>>(VectorScriptCoverage::new()));
    let isolate = inspector.isolate();
    let mut i: usize = 0;
    while i < coverage.script_count() {
        {
            rt::scoped!(CoverageScriptData, script_data = coverage.get_script_data(i));
            let script = script_data.get_script();
            rt::scoped!(unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>, functions = make_unique::<_, unique_ptr<VectorFunctionCoverage, default_delete<VectorFunctionCoverage>>>(VectorFunctionCoverage::new()));
            let mut j: usize = 0;
            while j < script_data.function_count() {
                {
                    rt::scoped!(CoverageFunctionData, function_data = script_data.get_function_data(j));
                    rt::scoped!(unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>, ranges = make_unique::<_, unique_ptr<VectorCoverageRange, default_delete<VectorCoverageRange>>>(VectorCoverageRange::new()));
                    // Add function range.
                    ranges.emplace_back_with_arg::<unique_ptr<CoverageRange, default_delete<CoverageRange>>, Ptr<unique_ptr<CoverageRange, default_delete<CoverageRange>>>>(Ptr::to(&mut rt::scoped(create_coverage_range(function_data.start_offset(), function_data.end_offset(), function_data.count() as i32)).0));
                    // Process inner blocks.
                    let mut k: usize = 0;
                    while k < function_data.block_count() {
                        {
                            rt::scoped!(CoverageBlockData, block_data = function_data.get_block_data(k));
                            ranges.emplace_back_with_arg::<unique_ptr<CoverageRange, default_delete<CoverageRange>>, Ptr<unique_ptr<CoverageRange, default_delete<CoverageRange>>>>(Ptr::to(&mut rt::scoped(create_coverage_range(block_data.start_offset(), block_data.end_offset(), block_data.count() as i32)).0));
                        }
                        k += 1;
                    }
                    rt::temp!(t, FunctionCoverageBuilder<0>);
                    rt::temp!(t_2, String16);
                    rt::temp!(t_3, unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>);
                    functions.emplace_back_with_arg::<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>, Ptr<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>>({
                        *t.p().m() = FunctionCoverage::create();
                        *t_3.p().m() = t.live().set_function_name({
                            to_protocol_string(t_2.p(), isolate, function_data.name().from_maybe(Local::<String>::new()));
                            t_2.live()
                        }).set_ranges(unique_ptr::new_move(ranges.p())).set_is_block_coverage(function_data.has_block_coverage()).build();
                        t_3.live()
                    });
                }
                j += 1;
            }
            rt::scoped!(String16, url = String16::new());
            let mut name = Local::<String>::new();
            if script.source_url().to_local(name.p()) && name.length() != 0 {
                rt::object!(String16, t = to_protocol_string(isolate, name));
                url.assign_move(t);
            } else if script.name().to_local(name.p()) && name.length() != 0 {
                rt::object!(String16, t = resource_name_to_url(inspector, name));
                url.assign_move(t);
            }
            rt::temp!(t, ScriptCoverageBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>);
            result.emplace_back_with_arg::<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>, Ptr<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>>({
                *t.p().m() = ScriptCoverage::create();
                *t_3.p().m() = t.live().set_script_id({
                    String16::from_integer(t_2.p(), script.id());
                    t_2.live()
                }).set_url(url.p()).set_functions(unique_ptr::new_move(functions.p())).build();
                t_3.live()
            });
        }
        i += 1;
    }
    out_result.assign_move::<(), (), ()>(result.p());
    DispatchResponse::success(ret);
}

impl V8ProfilerAgentImpl {
    pub unsafe fn take_precise_coverage(
        &self,
        ret: Ptr<DispatchResponse>,
        out_result: Ptr<unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>>,
        out_timestamp: Ptr<f64>,
    ) {
        if {
            rt::temp!(t, String16);
            !self.m_state.boolean_property(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_STARTED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Precise coverage has not been started.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_precise(self.m_isolate));
        *out_timestamp.m() = TimeTicks::now().since_origin().in_seconds_f();
        coverage_to_protocol(ret, self.m_session.inspector(), coverage.p(), out_result);
    }

    pub unsafe fn trigger_precise_coverage_delta_update(&self, occasion: Ptr<String16>) {
        if {
            rt::temp!(t, String16);
            !self.m_state.boolean_property(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_STARTED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        if {
            rt::temp!(t, String16);
            !self.m_state.boolean_property(
                {
                    t.p().construct_from_str(PRECISE_COVERAGE_ALLOW_TRIGGERED_UPDATES.p().cast());
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_precise(self.m_isolate));
        rt::scoped!(unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>, out_result = unique_ptr::<VectorScriptCoverage, default_delete<VectorScriptCoverage>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = coverage_to_protocol(self.m_session.inspector(), coverage.p(), out_result.p())
            );
        }
        let now = TimeTicks::now().since_origin().in_seconds_f();
        self.m_frontend.precise_coverage_delta_update(now, occasion, unique_ptr::new_move(out_result.p()));
    }

    pub unsafe fn get_best_effort_coverage(
        &self,
        ret: Ptr<DispatchResponse>,
        out_result: Ptr<unique_ptr<VectorScriptCoverage, default_delete<VectorScriptCoverage>>>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(Coverage, coverage = Coverage::collect_best_effort(self.m_isolate));
        coverage_to_protocol(ret, self.m_session.inspector(), coverage.p(), out_result);
    }

    pub unsafe fn next_profile_id(&self, ret: Ptr<String16>) {
        String16::from_integer(ret, relaxed_atomic_increment_i32(S_LAST_PROFILE_ID.p(), 1));
    }

    pub unsafe fn start_profiling(&self, title: Ptr<String16>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        if self.m_started_profiles_count == 0 {
            rt::dcheck!(self.m_profiler.is_null());
            self.m().m_profiler = CpuProfiler::make(
                self.m_isolate,
                CpuProfilingNamingMode::DebugNaming,
                CpuProfilingLoggingMode::LazyLogging,
            );
            let interval: i32 = {
                rt::temp!(t, String16);
                self.m_state.integer_property(
                    {
                        t.p().construct_from_str(SAMPLING_INTERVAL.p().cast());
                        t.live()
                    },
                    0,
                )
            };
            if interval != 0 {
                self.m_profiler.set_sampling_interval(interval);
            }
        }
        self.m().m_started_profiles_count = self.m_started_profiles_count.wrapping_add(1);
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                /* sampling_interval_us */ 0,
                MaybeLocal::new(),
                CpuProfileSource::Inspector
            )
        );
        rt::temp!(t, CpuProfilingOptions);
        self.m_profiler.start_profiling_cpu_profiling_options(
            to_v8_string(self.m_isolate, title),
            {
                t.p().construct_move(options);
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }

    pub unsafe fn stop_profiling(
        &self,
        title: Ptr<String16>,
        serialize: bool,
    ) -> unique_ptr<Profile, default_delete<Profile>> {
        let _handle_scope = rt::scoped(HandleScope::new(self.m_isolate));
        let profile = self.m_profiler.stop_profiling(to_v8_string(self.m_isolate, title));
        let mut result = unique_ptr::<Profile, default_delete<Profile>>::new();
        let _result = rt::guard(result.p());
        if !profile.is_null() {
            if serialize {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(create_cpu_profile(self.m_session.inspector(), profile)).0,
                ));
            }
            profile.delete();
        }
        self.m().m_started_profiles_count = self.m_started_profiles_count.wrapping_sub(1);
        if self.m_started_profiles_count == 0 {
            self.m_profiler.dispose();
            self.m().m_profiler = Ptr::null();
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
