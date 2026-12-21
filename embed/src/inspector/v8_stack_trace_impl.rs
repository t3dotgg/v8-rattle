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
    pub first_non_empty_source_url: unsafe extern "C" fn(*const V8StackTraceImpl) -> rt::InMemory<[u64; 3]>,
    pub is_empty: unsafe extern "C" fn(*const V8StackTraceImpl) -> bool,
    pub top_source_url: unsafe extern "C" fn(*const V8StackTraceImpl) -> rt::InMemory<[u64; 3]>,
    pub top_line_number: unsafe extern "C" fn(*const V8StackTraceImpl) -> i32,
    pub top_column_number: unsafe extern "C" fn(*const V8StackTraceImpl) -> i32,
    pub top_script_id: unsafe extern "C" fn(*const V8StackTraceImpl) -> i32,
    pub top_function_name: unsafe extern "C" fn(*const V8StackTraceImpl) -> rt::InMemory<[u64; 3]>,
    pub is_top_script_opaque: unsafe extern "C" fn(*const V8StackTraceImpl) -> bool,
    pub destroy: unsafe extern "C" fn(*mut V8StackTraceImpl),
    pub delete: unsafe extern "C" fn(*mut V8StackTraceImpl),
    pub build_inspector_object: unsafe extern "C" fn(*const V8StackTraceImpl, i32) -> u64,
    pub to_string: unsafe extern "C" fn(*const V8StackTraceImpl) -> u64,
    pub clone: unsafe extern "C" fn(*mut V8StackTraceImpl) -> u64,
    pub frames: unsafe extern "C" fn(*mut vector<V8StackFrame, allocator<V8StackFrame>>, *const V8StackTraceImpl),
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_first_non_empty_source_url(
    p0: *const V8StackTraceImpl,
) -> rt::InMemory<[u64; 3]> {
    rt::same_bytes((*p0).first_non_empty_source_url())
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_is_empty(p0: *const V8StackTraceImpl) -> bool { (*p0).is_empty() }

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_source_url(p0: *const V8StackTraceImpl) -> rt::InMemory<[u64; 3]> {
    rt::same_bytes((*p0).top_source_url())
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_line_number(p0: *const V8StackTraceImpl) -> i32 {
    (*p0).top_line_number()
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_column_number(p0: *const V8StackTraceImpl) -> i32 {
    (*p0).top_column_number()
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_script_id(p0: *const V8StackTraceImpl) -> i32 {
    (*p0).top_script_id()
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_top_function_name(
    p0: *const V8StackTraceImpl,
) -> rt::InMemory<[u64; 3]> {
    rt::same_bytes((*p0).top_function_name())
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_is_top_script_opaque(p0: *const V8StackTraceImpl) -> bool {
    (*p0).is_top_script_opaque()
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_destroy(p0: *mut V8StackTraceImpl) { (*p0).destroy() }

unsafe extern "C" fn v8_stack_trace_impl_vtable_delete(p0: *mut V8StackTraceImpl) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_build_inspector_object(p0: *const V8StackTraceImpl, p1: i32) -> u64 {
    rt::same_bytes((*p0).build_inspector_object(p1))
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_to_string(p0: *const V8StackTraceImpl) -> u64 {
    rt::same_bytes((*p0).to_string())
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_clone(p0: *mut V8StackTraceImpl) -> u64 {
    rt::same_bytes((*p0).clone())
}

unsafe extern "C" fn v8_stack_trace_impl_vtable_frames(
    p0: *mut vector<V8StackFrame, allocator<V8StackFrame>>,
    p1: *const V8StackTraceImpl,
) {
    (*p1).frames(Ptr::new(p0))
}

pub static V8_STACK_TRACE_IMPL_VTABLE: rt::Const<(rt::VTable<V8StackTraceImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    ret: Ptr<VectorStackFrame>,
    debugger: Ptr<V8Debugger>,
    v8_stack_trace: Local<StackTrace>,
    max_stack_size: i32,
) {
    let frame_count = v8_stack_trace.get_frame_count().min(max_stack_size);
    *ret.m() = VectorStackFrame::with_n(frame_count as usize);
    let _frames = rt::guard(ret);
    for i in 0..frame_count {
        rt::scoped!(
            shared_ptr<StackFrame>,
            t = debugger.symbolize(v8_stack_trace.get_frame(debugger.isolate(), i as u32))
        );
        ret.index_mut(i as usize).assign_move(t.p());
    }
    core::mem::forget(_frames);
}

pub unsafe fn v8_stack_trace_id_construct_for_cxx(i0: usize) -> usize {
    V8StackTraceId::construct(rt::this(Ptr::new(i0 as *mut V8StackTraceId)));
    0
}

pub unsafe fn v8_stack_trace_id_construct_for_cxx_with_id(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    V8StackTraceId::construct_with_id(
        rt::this(Ptr::new(i0 as *mut V8StackTraceId)),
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
        rt::this(Ptr::new(i0 as *mut V8StackTraceId)),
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
    V8StackTraceId::construct_with_json(
        rt::this(Ptr::new(i0 as *mut V8StackTraceId)),
        rt::from_c_words::<StringView, 3>([s0, s1, s2]),
    );
    0
}

pub unsafe fn v8_stack_trace_id_is_invalid_for_cxx(i0: usize) -> usize {
    let r = V8StackTraceId::is_invalid(rt::this(Ptr::new(i0 as *mut V8StackTraceId)));
    r as usize
}

pub unsafe fn v8_stack_trace_id_to_string_for_cxx(i0: usize) -> usize {
    let r = V8StackTraceId::to_string(rt::this(Ptr::new(i0 as *mut V8StackTraceId)));
    let w_r = rt::c_words::<unique_ptr<StringBuffer, default_delete<StringBuffer>>, 1>(r);
    w_r[0]
}

impl StackFrame {
    pub unsafe fn build_inspector_object(
        &self,
        client: Ptr<V8InspectorClient>,
    ) -> unique_ptr<CallFrame, default_delete<CallFrame>> {
        rt::scoped!(String16, frame_url = String16::new());
        let data_uri_prefix = c"data:".p();
        if {
            rt::object!(String16, t = self.m_source_url.substring(0, rt::strlen(data_uri_prefix)));
            rt::temp!(t_2, String16);
            (*t).ne({
                t_2.p().construct_from_str(data_uri_prefix);
                t_2.live()
            })
        } {
            frame_url.assign(self.m_source_url.p());
        }
        if !client.is_null() && !self.m_has_source_url_comment && frame_url.length() > 0 {
            rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = rt::same_bytes(((*client.cast::<Ptr<V8InspectorClientVtable>>()).resource_name_to_url)(client.raw(), Ptr::to(&mut to_string_view(self.m_source_url.p())).raw())));
            if url.to_bool() {
                let object = url.arrow();
                let mut t: StringView =
                    rt::same_bytes(((*object.cast::<Ptr<StringBufferVtable>>()).string)(object.raw()));
                rt::object!(String16, t_2 = to_string16(t.p()));
                frame_url.assign_move(t_2);
            }
        }
        rt::scoped!(CallFrameBuilder<0>, t = CallFrame::create());
        rt::temp!(t_2, String16);
        t.set_function_name(self.m_function_name.p())
            .set_script_id({
                String16::from_integer(t_2.p(), self.m_script_id);
                t_2.live()
            })
            .set_url(frame_url.p())
            .set_line_number(self.m_line_number)
            .set_column_number(self.m_column_number)
            .build()
    }
}

impl V8StackTraceImpl {
    pub unsafe fn create(
        debugger: Ptr<V8Debugger>,
        v8_stack_trace: Local<StackTrace>,
        max_stack_size: i32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let isolate = debugger.isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorStackFrame, frames = VectorStackFrame::new());
        if !v8_stack_trace.base.is_empty() && v8_stack_trace.get_frame_count() != 0 {
            rt::object!(VectorStackFrame, t = to_frames_vector(debugger, v8_stack_trace, max_stack_size));
            frames.assign_move_move(t);
        }
        let max_async_depth = debugger.max_async_call_chain_depth();
        rt::scoped!(shared_ptr<AsyncStackTrace>, async_parent = <shared_ptr<AsyncStackTrace>>::new());
        rt::local!(external_parent = V8StackTraceId::construct());
        if !v8_stack_trace.base.is_empty() {
            debugger.async_parent_for(v8_stack_trace.get_id(), async_parent.p(), external_parent);
        }
        if frames.empty() && !async_parent.to_bool() && external_parent.is_invalid() {
            return unique_ptr::new();
        }
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        rt::scoped!(VectorStackFrame, t = VectorStackFrame::new_move(frames.p()));
        p.construct(t.p(), max_async_depth, shared_ptr::new_copy(async_parent), external_parent);
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn capture(debugger: Ptr<V8Debugger>, max_stack_size: i32) -> unique_ptr<Self, default_delete<Self>> {
        let isolate = debugger.isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut v8_stack_trace = Local::<StackTrace>::new();
        if isolate.in_context() {
            v8_stack_trace = StackTrace::current_stack_trace(isolate, max_stack_size, STACK_TRACE_OPTIONS);
        }
        Self::create(debugger, v8_stack_trace, max_stack_size)
    }

    pub unsafe fn build_inspector_object(
        &self,
        max_async_depth: i32,
    ) -> unique_ptr<
        crate::gen_::include::inspector::Runtime::StackTrace,
        default_delete<crate::gen_::include::inspector::Runtime::StackTrace>,
    > {
        unique_ptr::from_unique_ptr_2::<_, ProtocolObject<Runtime::StackTrace>>(Ptr::to(
            &mut rt::scoped(self.build_inspector_object_impl_with_max_async_depth(
                Ptr::null(),
                max_async_depth.min(self.m_max_async_depth),
            ))
            .0,
        ))
    }
}

impl AsyncStackTrace {
    pub unsafe fn capture(
        debugger: Ptr<V8Debugger>,
        description: Ptr<String16>,
        skip_frame_count: i32,
    ) -> shared_ptr<Self> {
        let max_stack_size = debugger.max_call_stack_size_to_capture();
        let isolate = debugger.isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorStackFrame, frames = VectorStackFrame::new());
        rt::scoped!(shared_ptr<Self>, async_parent = <shared_ptr<Self>>::new());
        rt::local!(external_parent = V8StackTraceId::construct());
        if isolate.in_context() {
            let v8_stack_trace = StackTrace::current_stack_trace(isolate, max_stack_size, STACK_TRACE_OPTIONS);
            {
                rt::object!(VectorStackFrame, t = to_frames_vector(debugger, v8_stack_trace, max_stack_size));
                frames.assign_move_move(t);
            }
            if skip_frame_count > 0 && !frames.empty() {
                let to_skip = skip_frame_count.min(frames.size() as i32);
                frames.erase_wrap_iter_ptr___wrap_iter(
                    __wrap_iter::from_ptr(frames.begin_mut()),
                    __wrap_iter::from_ptr(frames.begin_mut().add(to_skip as isize)),
                );
            }
            debugger.async_parent_for(v8_stack_trace.get_id(), async_parent.p(), external_parent);
        }
        if frames.empty() && !async_parent.to_bool() && external_parent.is_invalid() {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if async_parent.to_bool()
            && frames.empty()
            && (async_parent.m_description.eq(description) || description.is_empty())
        {
            return shared_ptr::new_move(async_parent.p());
        }
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        rt::scoped!(VectorStackFrame, t = VectorStackFrame::new_move(frames.p()));
        p.construct(description, t.p(), shared_ptr::new_copy(async_parent), external_parent);
        shared_ptr::with_ptr::<shared_ptr_shared_ptr_default_delete<Self, Self>>(p)
    }
}
