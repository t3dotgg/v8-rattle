// Copyright 2016 the V8 project authors. All rights reserved.
//
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-stack-trace-impl.cc, src/inspector/v8-stack-trace-impl.h
// What libv8.so has in another form than src/inspector/v8_stack_trace_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringBufferVtable, V8InspectorClientVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImplVtable {
    pub first_non_empty_source_url: unsafe extern "C" fn(*const V8StackTraceImpl) -> StringView,
    pub is_empty: unsafe extern "C" fn(*const V8StackTraceImpl) -> bool,
    pub top_source_url: unsafe extern "C" fn(*const V8StackTraceImpl) -> StringView,
    pub top_line_number: unsafe extern "C" fn(*const V8StackTraceImpl) -> i32,
    pub top_column_number: unsafe extern "C" fn(*const V8StackTraceImpl) -> i32,
    pub top_script_id: unsafe extern "C" fn(*const V8StackTraceImpl) -> i32,
    pub top_function_name: unsafe extern "C" fn(*const V8StackTraceImpl) -> StringView,
    pub is_top_script_opaque: unsafe extern "C" fn(*const V8StackTraceImpl) -> bool,
    pub destroy: unsafe extern "C" fn(*mut V8StackTraceImpl),
    pub delete: unsafe extern "C" fn(*mut V8StackTraceImpl),
    pub build_inspector_object: unsafe extern "C" fn(*const V8StackTraceImpl, i32) -> usize,
    pub to_string: unsafe extern "C" fn(*const V8StackTraceImpl) -> usize,
    pub clone: unsafe extern "C" fn(*mut V8StackTraceImpl) -> usize,
    pub frames: unsafe extern "C" fn(*mut vector<V8StackFrame, allocator<V8StackFrame>>, *const V8StackTraceImpl),
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_first_non_empty_source_url(p0: *const V8StackTraceImpl) -> StringView {
    V8StackTraceImpl::first_non_empty_source_url(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_is_empty(p0: *const V8StackTraceImpl) -> bool {
    V8StackTraceImpl::is_empty(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_source_url(p0: *const V8StackTraceImpl) -> StringView {
    V8StackTraceImpl::top_source_url(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_line_number(p0: *const V8StackTraceImpl) -> i32 {
    V8StackTraceImpl::top_line_number(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_column_number(p0: *const V8StackTraceImpl) -> i32 {
    V8StackTraceImpl::top_column_number(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_script_id(p0: *const V8StackTraceImpl) -> i32 {
    V8StackTraceImpl::top_script_id(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_function_name(p0: *const V8StackTraceImpl) -> StringView {
    V8StackTraceImpl::top_function_name(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_is_top_script_opaque(p0: *const V8StackTraceImpl) -> bool {
    V8StackTraceImpl::is_top_script_opaque(p0)
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_destroy(p0: *mut V8StackTraceImpl) { V8StackTraceImpl::destroy(p0) }

unsafe extern "C" fn v8_stack_trace_impl_vtable_delete(p0: *mut V8StackTraceImpl) {
    V8StackTraceImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_build_inspector_object(p0: *const V8StackTraceImpl, p1: i32) -> usize {
    rt::same_bytes(V8StackTraceImpl::build_inspector_object(p0, p1))
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_to_string(p0: *const V8StackTraceImpl) -> usize {
    rt::same_bytes(V8StackTraceImpl::to_string(p0))
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_clone(p0: *mut V8StackTraceImpl) -> usize {
    rt::same_bytes(V8StackTraceImpl::clone(p0))
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_frames(
    p0: *mut vector<V8StackFrame, allocator<V8StackFrame>>,
    p1: *const V8StackTraceImpl,
) {
    V8StackTraceImpl::frames(p0, p1)
}

pub static V8_STACK_TRACE_IMPL_VTABLE: rt::Const<(rt::VTable<V8StackTraceImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8StackTraceImplVtable {
            first_non_empty_source_url: v8_stack_trace_impl_vtable_first_non_empty_source_url,
            is_empty: v8_stack_trace_impl_vtable_is_empty,
            top_source_url: v8_stack_trace_impl_vtable_top_source_url,
            top_line_number: v8_stack_trace_impl_vtable_top_line_number,
            top_column_number: v8_stack_trace_impl_vtable_top_column_number,
            top_script_id: v8_stack_trace_impl_vtable_top_script_id,
            top_function_name: v8_stack_trace_impl_vtable_top_function_name,
            is_top_script_opaque: v8_stack_trace_impl_vtable_is_top_script_opaque,
            destroy: v8_stack_trace_impl_vtable_destroy,
            delete: v8_stack_trace_impl_vtable_delete,
            build_inspector_object: v8_stack_trace_impl_vtable_build_inspector_object,
            to_string: v8_stack_trace_impl_vtable_to_string,
            clone: v8_stack_trace_impl_vtable_clone,
            frames: v8_stack_trace_impl_vtable_frames,
        },
    },));

pub const STACK_TRACE_OPTIONS: StackTraceOptions =
    StackTrace::DETAILED | StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS;

pub unsafe fn to_frames_vector(
    ret: *mut VectorStackFrame,
    debugger: *mut V8Debugger,
    v8_stack_trace: Local<StackTrace>,
    max_stack_size: i32,
) {
    let frame_count =
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const v8_stack_trace)).min(max_stack_size);
    *ret = VectorStackFrame::with_n(frame_count as usize);
    let _frames = rt::guard(ret);
    for i in 0..frame_count {
        {
            rt::temp!(t, shared_ptr<StackFrame>);
            *t.p() = V8Debugger::symbolize(
                debugger,
                StackTrace::get_frame(
                    Local::<StackTrace>::arrow(&raw const v8_stack_trace),
                    V8Debugger::isolate(debugger),
                    i as u32,
                ),
            );
            let a = t.live();
            <shared_ptr<StackFrame>>::assign_move(VectorStackFrame::index_mut(ret, i as usize), a);
        }
    }
    core::mem::forget(_frames);
}

pub unsafe fn v8_stack_trace_id_construct_for_cxx(i0: usize) -> usize {
    V8StackTraceId::construct(i0 as *mut V8StackTraceId);
    0
}

pub unsafe fn v8_stack_trace_id_construct_for_cxx_with_id(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    V8StackTraceId::construct_with_id(
        i0 as *mut V8StackTraceId,
        i1 as usize,
        rt::from_c_words::<pair<isize, isize>, 2>([i2, i3]),
    );
    0
}

pub unsafe fn v8_stack_trace_id_construct_for_cxx_with_id_and_should_pause(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    V8StackTraceId::construct_with_id_and_should_pause(
        i0 as *mut V8StackTraceId,
        i1 as usize,
        rt::from_c_words::<pair<isize, isize>, 2>([i2, i3]),
        i4 as u8 != 0,
    );
    0
}

pub unsafe fn v8_stack_trace_id_construct_for_cxx_with_json(
    i0: usize,
    _1: usize,
    _2: usize,
    _3: usize,
    _4: usize,
    _5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
) -> usize {
    V8StackTraceId::construct_with_json(i0 as *mut V8StackTraceId, rt::from_c_words::<StringView, 3>([s0, s1, s2]));
    0
}

pub unsafe fn v8_stack_trace_id_is_invalid_for_cxx(i0: usize) -> usize {
    let r = V8StackTraceId::is_invalid(i0 as *const V8StackTraceId);
    r as usize
}

pub unsafe fn v8_stack_trace_id_to_string_for_cxx(i0: usize) -> usize {
    let r = V8StackTraceId::to_string(i0 as *mut V8StackTraceId);
    let w_r = rt::c_words::<unique_ptr<StringBuffer, default_delete<StringBuffer>>, 1>(r);
    w_r[0]
}

impl StackFrame {
    pub unsafe fn build_inspector_object(
        this: *const Self,
        client: *mut V8InspectorClient,
    ) -> unique_ptr<CallFrame, default_delete<CallFrame>> {
        rt::scoped!(String16, frame_url = String16::new());
        let data_uri_prefix: *const i8 = c"data:".as_ptr();
        if {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            String16::substring(t.p(), &raw const (*this).m_source_url, 0, rt::strlen(data_uri_prefix));
            String16::ne(t.live(), {
                String16::construct_from_str(t_2.p(), data_uri_prefix);
                t_2.live()
            })
        } {
            String16::assign(&raw mut frame_url, &raw const (*this).m_source_url);
        }
        if !client.is_null() && !(*this).m_has_source_url_comment && String16::length(&raw const frame_url) > 0 {
            rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = rt::same_bytes(((**(client as *const *const V8InspectorClientVtable)).resource_name_to_url)(client, &to_string_view(&raw const (*this).m_source_url))));
            if url.to_bool() {
                {
                    let mut t = rt::room!(StringView);
                    rt::temp!(t_2, String16);
                    to_string16(t_2.p(), {
                        let object = url.arrow() as *const StringBuffer;
                        t = ((**(object as *const *const StringBufferVtable)).string)(object);
                        &raw const t
                    });
                    String16::assign_move(&raw mut frame_url, t_2.live());
                }
            }
        }
        {
            rt::temp!(t, CallFrameBuilder<0>);
            rt::temp!(t_2, String16);
            *t.p() = CallFrame::create();
            CallFrameBuilder::<62>::build(CallFrameBuilder::<30>::set_column_number(
                CallFrameBuilder::<14>::set_line_number(
                    CallFrameBuilder::<6>::set_url(
                        CallFrameBuilder::<2>::set_script_id(
                            CallFrameBuilder::<0>::set_function_name(t.live(), &raw const (*this).m_function_name),
                            {
                                String16::from_integer(t_2.p(), (*this).m_script_id);
                                t_2.live()
                            },
                        ),
                        &raw const frame_url,
                    ),
                    (*this).m_line_number,
                ),
                (*this).m_column_number,
            ))
        }
    }
}

impl V8StackTraceImpl {
    pub unsafe fn create(
        debugger: *mut V8Debugger,
        v8_stack_trace: Local<StackTrace>,
        max_stack_size: i32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let isolate = V8Debugger::isolate(debugger);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorStackFrame, frames = VectorStackFrame::new());
        if !v8_stack_trace.base.base.is_empty()
            && StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const v8_stack_trace)) != 0
        {
            {
                rt::temp!(t, VectorStackFrame);
                to_frames_vector(t.p(), debugger, v8_stack_trace, max_stack_size);
                VectorStackFrame::assign_move_move(&raw mut frames, t.live());
            }
        }
        let max_async_depth = V8Debugger::max_async_call_chain_depth(debugger);
        rt::scoped!(shared_ptr<AsyncStackTrace>, async_parent = <shared_ptr<AsyncStackTrace>>::new());
        rt::local!(external_parent = V8StackTraceId::construct());
        if !v8_stack_trace.base.base.is_empty() {
            V8Debugger::async_parent_for(
                debugger,
                StackTrace::get_id(Local::<StackTrace>::arrow(&raw const v8_stack_trace)),
                &raw mut async_parent,
                external_parent,
            );
        }
        if VectorStackFrame::empty(&raw const frames)
            && !async_parent.to_bool()
            && V8StackTraceId::is_invalid(external_parent)
        {
            return unique_ptr::new();
        }
        {
            rt::temp!(t, VectorStackFrame);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            *t.p() = VectorStackFrame::new_move(&raw mut frames);
            Self::construct(
                p,
                t.live(),
                max_async_depth,
                <shared_ptr<AsyncStackTrace>>::new_copy(async_parent),
                external_parent,
            );
            unique_ptr::<Self, default_delete<Self>>::with_p(p)
        }
    }

    pub unsafe fn capture(debugger: *mut V8Debugger, max_stack_size: i32) -> unique_ptr<Self, default_delete<Self>> {
        let isolate = V8Debugger::isolate(debugger);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut v8_stack_trace = Local::<StackTrace>::new();
        if Isolate::in_context(isolate) {
            v8_stack_trace = StackTrace::current_stack_trace(isolate, max_stack_size, STACK_TRACE_OPTIONS);
        }
        Self::create(debugger, v8_stack_trace, max_stack_size)
    }

    pub unsafe fn build_inspector_object(
        this: *const Self,
        max_async_depth: i32,
    ) -> unique_ptr<
        crate::gen_::include::inspector::Runtime::StackTrace,
        default_delete<crate::gen_::include::inspector::Runtime::StackTrace>,
    > {
        unique_ptr::from_unique_ptr_2::<Runtime::StackTrace, ProtocolObject<Runtime::StackTrace>>(
            &mut rt::scoped(Self::build_inspector_object_impl_with_max_async_depth(
                this,
                std::ptr::null_mut::<V8Debugger>(),
                max_async_depth.min((*this).m_max_async_depth),
            ))
            .0,
        )
    }
}

impl AsyncStackTrace {
    pub unsafe fn capture(
        debugger: *mut V8Debugger,
        description: *const String16,
        skip_frame_count: i32,
    ) -> shared_ptr<Self> {
        let max_stack_size = V8Debugger::max_call_stack_size_to_capture(debugger);
        let isolate = V8Debugger::isolate(debugger);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorStackFrame, frames = VectorStackFrame::new());
        rt::scoped!(shared_ptr<Self>, async_parent = <shared_ptr<Self>>::new());
        rt::local!(external_parent = V8StackTraceId::construct());
        if Isolate::in_context(isolate) {
            let v8_stack_trace = StackTrace::current_stack_trace(isolate, max_stack_size, STACK_TRACE_OPTIONS);
            {
                rt::temp!(t, VectorStackFrame);
                to_frames_vector(t.p(), debugger, v8_stack_trace, max_stack_size);
                VectorStackFrame::assign_move_move(&raw mut frames, t.live());
            }
            if skip_frame_count > 0 && !VectorStackFrame::empty(&raw const frames) {
                let to_skip = skip_frame_count.min(VectorStackFrame::size(&raw const frames) as i32);
                VectorStackFrame::erase_wrap_iter_ptr___wrap_iter(
                    &raw mut frames,
                    __wrap_iter::<*const shared_ptr<StackFrame>>::from_ptr(VectorStackFrame::begin_mut(
                        &raw mut frames,
                    )),
                    __wrap_iter::<*const shared_ptr<StackFrame>>::from_ptr(
                        VectorStackFrame::begin_mut(&raw mut frames).add(to_skip as isize),
                    ),
                );
            }
            V8Debugger::async_parent_for(
                debugger,
                StackTrace::get_id(Local::<StackTrace>::arrow(&raw const v8_stack_trace)),
                &raw mut async_parent,
                external_parent,
            );
        }
        if VectorStackFrame::empty(&raw const frames)
            && !async_parent.to_bool()
            && V8StackTraceId::is_invalid(external_parent)
        {
            return <shared_ptr<Self>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if async_parent.to_bool()
            && VectorStackFrame::empty(&raw const frames)
            && (String16::eq(&raw const (*async_parent.arrow()).m_description, description)
                || String16::is_empty(description))
        {
            return <shared_ptr<Self>>::new_move(&raw mut async_parent);
        }
        {
            rt::temp!(t, VectorStackFrame);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            *t.p() = VectorStackFrame::new_move(&raw mut frames);
            Self::construct(p, description, t.live(), <shared_ptr<Self>>::new_copy(async_parent), external_parent);
            <shared_ptr<Self>>::with_p::<
                unique_ptr<Self, default_delete<Self>>,
                Self,
                shared_ptr_shared_ptr_default_delete<Self, Self>,
            >(p)
        }
    }
}
