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

use crate::gen_::src::inspector::protocol::Runtime;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value};
use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, CallFrameBuilder, StackTraceId, StackTraceIdBuilder};
use crate::include::v8_debug::StackTraceOptions;
use crate::include::v8_inspector::{
    StringBuffer, StringView, V8InspectorClient, V8StackFrame, V8StackTrace, V8StackTraceId,
};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    allocator, default_delete, make_unique, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr, weak_ptr,
};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorCallFrame_2, VectorStackFrame, vector};
use crate::src::inspector::string_16::{String16, String16Builder, add};
use crate::src::inspector::string_util::{
    stack_trace_id_to_string, string_buffer_from, string_buffer_from_u8, to_string16, to_string_view,
};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::third_party::inspector_protocol::crdtp::json::{
    convert_cbor_to_json, convert_json_to_cbor, convert_json_to_cbor_u16,
};
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::gen_::include::inspector::Runtime::StackTrace;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_debug;
#[cfg(feature = "libv8.so")]
use crate::include::v8_debug::StackTrace;
#[cfg(feature = "dchecks")]
use crate::{include::v8_message::Message};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrame {
    pub m_function_name: String16,
    pub m_script_id: i32,
    pub m_source_url: String16,
    /// 0-based.
    pub m_line_number: i32,
    /// 0-based.
    pub m_column_number: i32,
    pub m_has_source_url_comment: bool,
    pub m_is_script_opaque: bool,
}

impl StackFrame {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_source_url.destroy();
        self.m_function_name.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImpl {
    pub base: V8StackTrace,
    pub m_frames: VectorStackFrame,
    pub m_max_async_depth: i32,
    pub m_async_parent: weak_ptr<AsyncStackTrace>,
    pub m_external_parent: V8StackTraceId,
}

rt::derives!(V8StackTraceImpl, base: V8StackTrace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImplStackFrameIterator {
    pub m_current_it: __wrap_iter<Ptr<shared_ptr<StackFrame>>>,
    pub m_current_end: __wrap_iter<Ptr<shared_ptr<StackFrame>>>,
    pub m_parent: Ptr<AsyncStackTrace>,
}

impl V8StackTraceImpl {
    pub const DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE: i32 = 200;

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8StackTraceImplVtable>>()).delete)(self.p().raw()) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImplVtable {
    pub first_non_empty_source_url: unsafe fn(*const V8StackTraceImpl) -> StringView,
    pub is_empty: unsafe fn(*const V8StackTraceImpl) -> bool,
    pub top_source_url: unsafe fn(*const V8StackTraceImpl) -> StringView,
    pub top_line_number: unsafe fn(*const V8StackTraceImpl) -> i32,
    pub top_column_number: unsafe fn(*const V8StackTraceImpl) -> i32,
    pub top_script_id: unsafe fn(*const V8StackTraceImpl) -> i32,
    pub top_function_name: unsafe fn(*const V8StackTraceImpl) -> StringView,
    pub is_top_script_opaque: unsafe fn(*const V8StackTraceImpl) -> bool,
    pub destroy: unsafe fn(*mut V8StackTraceImpl),
    pub delete: unsafe fn(*mut V8StackTraceImpl),
    pub build_inspector_object:
        unsafe fn(*const V8StackTraceImpl, i32) -> unique_ptr<StackTrace, default_delete<StackTrace>>,
    pub to_string: unsafe fn(*const V8StackTraceImpl) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub clone: unsafe fn(*mut V8StackTraceImpl) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>>,
    pub frames: unsafe fn(*mut vector<V8StackFrame, allocator<V8StackFrame>>, *const V8StackTraceImpl),
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_STACK_TRACE_IMPL_VTABLE: rt::Const<(rt::VTable<V8StackTraceImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: V8StackTraceImplVtable {
            first_non_empty_source_url: |p0| unsafe { (*p0).first_non_empty_source_url() },
            is_empty: |p0| unsafe { (*p0).is_empty() },
            top_source_url: |p0| unsafe { (*p0).top_source_url() },
            top_line_number: |p0| unsafe { (*p0).top_line_number() },
            top_column_number: |p0| unsafe { (*p0).top_column_number() },
            top_script_id: |p0| unsafe { (*p0).top_script_id() },
            top_function_name: |p0| unsafe { (*p0).top_function_name() },
            is_top_script_opaque: |p0| unsafe { (*p0).is_top_script_opaque() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            build_inspector_object: |p0, p1| unsafe { (*p0).build_inspector_object(p1) },
            to_string: |p0| unsafe { (*p0).to_string() },
            clone: |p0| unsafe { (*p0).clone() },
            frames: |p0, p1| unsafe { (*p1).frames(Ptr::new(p0)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncStackTrace {
    pub m_id: usize,
    pub m_description: String16,
    pub m_frames: VectorStackFrame,
    pub m_async_parent: weak_ptr<AsyncStackTrace>,
    pub m_external_parent: V8StackTraceId,
}

impl AsyncStackTrace {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_async_parent.destroy();
        self.m_frames.destroy_2();
        self.m_description.destroy();
    }

    #[inline]
    pub unsafe fn frames(&self) -> Ptr<VectorStackFrame> { self.m_frames.p() }
}

pub static ID: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"id"));

pub static DEBUGGER_ID: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"debuggerId"));

pub static SHOULD_PAUSE: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"shouldPause"));

#[cfg(not(feature = "libv8.so"))]
pub const STACK_TRACE_OPTIONS: StackTraceOptions =
    v8_debug::StackTrace::DETAILED | v8_debug::StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS;

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn to_frames_vector(
    ret: Ptr<VectorStackFrame>,
    debugger: Ptr<V8Debugger>,
    v8_stack_trace: Local<v8_debug::StackTrace>,
    max_stack_size: i32,
) {
    rt::dcheck!(debugger.isolate().in_context());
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

pub unsafe fn build_inspector_object_common(
    debugger: Ptr<V8Debugger>,
    frames: Ptr<VectorStackFrame>,
    description: Ptr<String16>,
    async_parent: Ptr<shared_ptr<AsyncStackTrace>>,
    external_parent: Ptr<V8StackTraceId>,
    max_async_depth: i32,
) -> unique_ptr<Runtime::StackTrace, default_delete<Runtime::StackTrace>> {
    if async_parent.to_bool() && frames.empty() && (*description).eq(async_parent.description()) {
        return async_parent.build_inspector_object(debugger, max_async_depth);
    }
    rt::scoped!(unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>, inspector_frames = make_unique::<_, unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>>(VectorCallFrame_2::new()));
    for frame in rt::each(frames.begin().__i, frames.end().__i) {
        let mut client: Ptr<V8InspectorClient> = Ptr::null();
        if !debugger.is_null() && !debugger.inspector().is_null() {
            client = debugger.inspector().client();
        }
        inspector_frames.emplace_back_with_arg::<unique_ptr<CallFrame, default_delete<CallFrame>>, Ptr<unique_ptr<CallFrame, default_delete<CallFrame>>>>(Ptr::to(&mut rt::scoped(frame.build_inspector_object(client)).0));
    }
    let mut stack_trace = Ptr::to(&mut rt::scoped(Runtime::StackTrace::create()).0)
        .set_call_frames(unique_ptr::new_move(inspector_frames.p()))
        .build();
    let _stack_trace = rt::guard(stack_trace.p());
    if !description.is_empty() {
        stack_trace.set_description(description);
    }
    if async_parent.to_bool() {
        if max_async_depth > 0 {
            stack_trace.set_parent(async_parent.build_inspector_object(debugger, max_async_depth - 1));
        } else if !debugger.is_null() {
            rt::temp!(t, StackTraceIdBuilder<0>);
            rt::temp!(t_2, String16);
            stack_trace.set_parent_id(
                ({
                    *t.p().m() = StackTraceId::create();
                    t.live()
                })
                .set_id({
                    stack_trace_id_to_string(
                        t_2.p(),
                        AsyncStackTrace::store(debugger, shared_ptr::new_copy(*async_parent)),
                    );
                    t_2.live()
                })
                .build(),
            );
        }
    }
    if !external_parent.is_invalid() {
        let t = rt::room!(V8DebuggerId);
        rt::temp!(t_2, StackTraceIdBuilder<0>);
        rt::temp!(t_3, String16);
        rt::temp!(t_4, String16);
        stack_trace.set_parent_id(
            ({
                *t_2.p().m() = StackTraceId::create();
                t_2.live()
            })
            .set_id({
                stack_trace_id_to_string(t_3.p(), external_parent.id);
                t_3.live()
            })
            .set_debugger_id({
                t.construct(external_parent.debugger_id);
                t.to_string(t_4.p());
                t_4.live()
            })
            .build(),
        );
    }
    core::mem::forget(_stack_trace);
    stack_trace
}

impl V8StackTraceId {
    pub unsafe fn construct(&self) {
        self.m().id = 0;
        self.m().debugger_id = V8DebuggerId::new().pair();
        self.m().should_pause = false;
    }

    pub unsafe fn construct_with_id(&self, id: usize, debugger_id: pair<isize, isize>) {
        self.m().id = id;
        self.m().debugger_id = debugger_id;
        self.m().should_pause = false;
    }

    pub unsafe fn construct_with_id_and_should_pause(
        &self,
        id: usize,
        debugger_id: pair<isize, isize>,
        should_pause: bool,
    ) {
        self.m().id = id;
        self.m().debugger_id = debugger_id;
        self.m().should_pause = should_pause;
    }

    pub unsafe fn construct_with_json(&self, json: StringView) {
        self.m().id = 0;
        self.m().debugger_id = V8DebuggerId::new().pair();
        self.m().should_pause = false;
        if json.length() == 0 {
            return;
        }
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        if json.is8_bit() {
            convert_json_to_cbor(span::with_first(json.characters8(), json.length()), cbor.p());
        } else {
            convert_json_to_cbor_u16(span::with_first(json.characters16(), json.length()), cbor.p());
        }
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, dict = DictionaryValue::cast_unique_ptr(Value::parse_binary(cbor.data_mut(), cbor.size())));
        if !dict.to_bool() {
            return;
        }
        rt::scoped!(String16, s = String16::new());
        if {
            rt::temp!(t, String16);
            !dict.get_string(
                {
                    t.p().construct_from_str(ID.p().cast());
                    t.live()
                },
                s.p(),
            )
        } {
            return;
        }
        let mut is_ok = false;
        let parsed_id = s.to_integer64(is_ok.p());
        if !is_ok || parsed_id == 0 {
            return;
        }
        if {
            rt::temp!(t, String16);
            !dict.get_string(
                {
                    t.p().construct_from_str(DEBUGGER_ID.p().cast());
                    t.live()
                },
                s.p(),
            )
        } {
            return;
        }
        rt::local!(debugger_id = V8DebuggerId::construct_from_string16(s.p()));
        if !debugger_id.is_valid() {
            return;
        }
        if {
            rt::temp!(t, String16);
            !dict.get_boolean(
                {
                    t.p().construct_from_str(SHOULD_PAUSE.p().cast());
                    t.live()
                },
                self.should_pause.p(),
            )
        } {
            return;
        }
        self.m().id = parsed_id as usize;
        self.debugger_id.assign_move(Ptr::to(&mut debugger_id.pair()));
    }

    pub unsafe fn is_invalid(&self) -> bool { self.id == 0 }

    pub unsafe fn to_string(&self) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        if self.is_invalid() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, dict = DictionaryValue::create());
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            dict.set_string(
                {
                    t.p().construct_from_str(ID.p().cast());
                    t.live()
                },
                {
                    String16::from_integer64(t_2.p(), self.id as isize);
                    t_2.live()
                },
            );
        }
        {
            let t = rt::room!(V8DebuggerId);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            dict.set_string(
                {
                    t_2.p().construct_from_str(DEBUGGER_ID.p().cast());
                    t_2.live()
                },
                {
                    t.construct(self.debugger_id);
                    t.to_string(t_3.p());
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, String16);
            dict.set_boolean(
                {
                    t.p().construct_from_str(SHOULD_PAUSE.p().cast());
                    t.live()
                },
                self.should_pause,
            );
        }
        rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
        {
            rt::object!(vector<u8, allocator<u8>>, t = dict.serialize());
            convert_cbor_to_json(span_from_vector(t), json.p());
        }
        string_buffer_from_u8(Ptr::to(&mut rt::scoped(vector::new_move(json.p())).0))
    }
}

impl StackFrame {
    pub unsafe fn construct(
        &self,
        function_name: Ptr<String16>,
        script_id: i32,
        source_url: Ptr<String16>,
        line_number: i32,
        column_number: i32,
        has_source_url_comment: bool,
        is_script_opaque: bool,
    ) {
        self.m().m_function_name = String16::new_move(function_name);
        self.m().m_script_id = script_id;
        self.m().m_source_url = String16::new_move(source_url);
        self.m().m_line_number = line_number;
        self.m().m_column_number = column_number;
        self.m().m_has_source_url_comment = has_source_url_comment;
        self.m().m_is_script_opaque = is_script_opaque;
        rt::dcheck!(Message::NO_LINE_NUMBER_INFO != self.m_line_number.wrapping_add(1));
        rt::dcheck!(Message::NO_COLUMN_INFO != self.m_column_number.wrapping_add(1));
    }

    pub unsafe fn function_name(&self) -> Ptr<String16> { self.m_function_name.p() }

    pub unsafe fn script_id(&self) -> i32 { self.m_script_id }

    pub unsafe fn source_url(&self) -> Ptr<String16> { self.m_source_url.p() }

    /// 0-based.
    pub unsafe fn line_number(&self) -> i32 { self.m_line_number }

    /// 0-based.
    pub unsafe fn column_number(&self) -> i32 { self.m_column_number }

    pub unsafe fn is_script_opaque(&self) -> bool { self.m_is_script_opaque }

    #[cfg(not(feature = "libv8.so"))]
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
            rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = client.dyn_resource_name_to_url(Ptr::to(&mut to_string_view(self.m_source_url.p()))));
            if url.to_bool() {
                let mut t = url.string();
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

    pub unsafe fn is_equal(&self, frame: Ptr<Self>) -> bool {
        self.m_script_id == frame.m_script_id
            && self.m_line_number == frame.m_line_number
            && self.m_column_number == frame.m_column_number
    }
}

impl V8StackTraceImpl {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create(
        debugger: Ptr<V8Debugger>,
        v8_stack_trace: Local<v8_debug::StackTrace>,
        max_stack_size: i32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        rt::dcheck!(!debugger.is_null());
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

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn capture(debugger: Ptr<V8Debugger>, max_stack_size: i32) -> unique_ptr<Self, default_delete<Self>> {
        rt::dcheck!(!debugger.is_null());
        let isolate = debugger.isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut v8_stack_trace = Local::<v8_debug::StackTrace>::new();
        if isolate.in_context() {
            v8_stack_trace = v8_debug::StackTrace::current_stack_trace(isolate, max_stack_size, STACK_TRACE_OPTIONS);
        }
        Self::create(debugger, v8_stack_trace, max_stack_size)
    }

    pub unsafe fn construct(
        &self,
        frames: Ptr<VectorStackFrame>,
        max_async_depth: i32,
        mut async_parent: shared_ptr<AsyncStackTrace>,
        external_parent: Ptr<V8StackTraceId>,
    ) {
        let _async_parent = rt::guard(async_parent.p());
        *self.p().cast::<V8StackTrace>().m() = V8StackTrace::new();
        self.m().vptr = Ptr::new(rt::table!(V8_STACK_TRACE_IMPL_VTABLE));
        self.m().m_frames = VectorStackFrame::new_move(frames);
        self.m().m_max_async_depth = max_async_depth;
        self.m().m_async_parent = weak_ptr::from_shared_ptr(async_parent);
        self.m().m_external_parent = *external_parent;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_STACK_TRACE_IMPL_VTABLE));
        self.m_async_parent.destroy();
        self.m_frames.destroy_2();
        V8StackTrace::destroy(self);
    }

    /// V8StackTrace implementation.
    /// This method drops the async stack trace.
    pub unsafe fn clone(&self) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
        rt::local!(t, V8StackTraceId);
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        rt::scoped!(VectorStackFrame, t_2 = VectorStackFrame::new_copy_vector_3(self.m_frames.p()));
        p.construct(t_2.p(), 0, shared_ptr::new(), {
            t.construct();
            t
        });
        unique_ptr::with_ptr(p.cast())
    }

    pub unsafe fn first_non_empty_source_url(&self) -> StringView {
        rt::local!(current = V8StackTraceImplStackFrameIterator::construct(self.p()));
        while !current.done() {
            if current.frame().source_url().length() != 0 {
                return to_string_view(current.frame().source_url());
            }
            current.next();
        }
        StringView::new()
    }

    pub unsafe fn is_empty(&self) -> bool { self.m_frames.empty() }

    pub unsafe fn top_source_url(&self) -> StringView { to_string_view(self.m_frames.index(0).source_url()) }

    /// 1-based.
    pub unsafe fn top_line_number(&self) -> i32 { self.m_frames.index(0).line_number().wrapping_add(1) }

    /// 1-based.
    pub unsafe fn top_column_number(&self) -> i32 { self.m_frames.index(0).column_number().wrapping_add(1) }

    pub unsafe fn top_script_id(&self) -> i32 { self.m_frames.index(0).script_id() }

    pub unsafe fn top_function_name(&self) -> StringView { to_string_view(self.m_frames.index(0).function_name()) }

    pub unsafe fn is_top_script_opaque(&self) -> bool { self.m_frames.index(0).is_script_opaque() }

    pub unsafe fn frames(&self, ret: Ptr<vector<V8StackFrame, allocator<V8StackFrame>>>) {
        *ret.m() = vector::new();
        let _ret = rt::guard(ret);
        ret.reserve(self.m_frames.size());
        for frame in rt::each(self.m_frames.begin().__i, self.m_frames.end().__i) {
            if frame.to_bool() {
                ret.emplace_back_with_arg::<V8StackFrame, Ptr<V8StackFrame>>(Ptr::to(&mut V8StackFrame {
                    source_url: to_string_view(frame.source_url()),
                    function_name: to_string_view(frame.function_name()),
                    line_number: frame.line_number().wrapping_add(1),
                    column_number: frame.column_number().wrapping_add(1),
                    script_id: frame.script_id(),
                }));
            }
        }
        core::mem::forget(_ret);
    }

    pub unsafe fn build_inspector_object_impl(
        &self,
        debugger: Ptr<V8Debugger>,
    ) -> unique_ptr<Runtime::StackTrace, default_delete<Runtime::StackTrace>> {
        self.build_inspector_object_impl_with_max_async_depth(debugger, self.m_max_async_depth)
    }

    pub unsafe fn build_inspector_object_impl_with_max_async_depth(
        &self,
        debugger: Ptr<V8Debugger>,
        max_async_depth: i32,
    ) -> unique_ptr<Runtime::StackTrace, default_delete<Runtime::StackTrace>> {
        build_inspector_object_common(
            debugger,
            self.m_frames.p(),
            Ptr::to(&mut rt::scoped(String16::new()).0),
            Ptr::to(&mut rt::scoped(self.m_async_parent.lock()).0),
            self.m_external_parent.p(),
            max_async_depth,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn build_inspector_object(
        &self,
        max_async_depth: i32,
    ) -> unique_ptr<StackTrace, default_delete<StackTrace>> {
        unique_ptr::from_unique_ptr_2::<_, ProtocolObject<Runtime::StackTrace>>(Ptr::to(
            &mut rt::scoped(self.build_inspector_object_impl_with_max_async_depth(
                Ptr::null(),
                max_async_depth.min(self.m_max_async_depth),
            ))
            .0,
        ))
    }

    pub unsafe fn to_string(&self) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        rt::object!(stack_trace = String16Builder::construct());
        let mut i: usize = 0;
        while i < self.m_frames.size() {
            let frame = (*self.m_frames.index(i)).deref();
            {
                rt::temp!(t, String16);
                if frame.function_name().length() != 0 {
                    *t.p().m() = String16::new_copy(frame.function_name());
                } else {
                    t.p().construct_from_str(c"(anonymous function)".p());
                }
                rt::object!(String16, t_2 = add(c"\n    at ".p(), t.live()));
                stack_trace.append(t_2);
            }
            {
                rt::object!(t = String16::construct_from_str(c" (".p()));
                stack_trace.append(t);
            }
            stack_trace.append(frame.source_url());
            stack_trace.append_i8(b':' as i8);
            {
                rt::object!(t = String16::from_integer(frame.line_number().wrapping_add(1)));
                stack_trace.append(t);
            }
            stack_trace.append_i8(b':' as i8);
            {
                rt::object!(t = String16::from_integer(frame.column_number().wrapping_add(1)));
                stack_trace.append(t);
            }
            stack_trace.append_i8(b')' as i8);
            i += 1;
        }
        rt::object!(String16, t = stack_trace.to_string());
        string_buffer_from(t)
    }

    pub unsafe fn is_equal_ignoring_top_frame(&self, stack_trace: Ptr<Self>) -> bool {
        rt::local!(current = V8StackTraceImplStackFrameIterator::construct(self.p()));
        rt::local!(target = V8StackTraceImplStackFrameIterator::construct(stack_trace));
        current.next();
        target.next();
        while !current.done() && !target.done() {
            if !current.frame().is_equal(target.frame()) {
                return false;
            }
            current.next();
            target.next();
        }
        current.done() == target.done()
    }
}

impl V8StackTraceImplStackFrameIterator {
    pub unsafe fn construct(&self, stack_trace: Ptr<V8StackTraceImpl>) {
        self.m().m_current_it = stack_trace.m_frames.begin();
        self.m().m_current_end = stack_trace.m_frames.end();
        self.m().m_parent = { rt::scoped(stack_trace.m_async_parent.lock()).0.get() };
    }

    pub unsafe fn next(&self) {
        if eq_wrap_iter(self.m_current_it, self.m_current_end) {
            return;
        }
        self.m_current_it.inc();
        while eq_wrap_iter(self.m_current_it, self.m_current_end) && !self.m_parent.is_null() {
            let frames = self.m_parent.frames();
            self.m().m_current_it = frames.begin();
            self.m().m_current_end = frames.end();
            self.m().m_parent = rt::scoped(rt::scoped(self.m_parent.parent()).0.lock()).0.get();
        }
    }

    pub unsafe fn done(&self) -> bool { eq_wrap_iter(self.m_current_it, self.m_current_end) }

    pub unsafe fn frame(&self) -> Ptr<StackFrame> { self.m_current_it.get() }
}

impl AsyncStackTrace {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn capture(
        debugger: Ptr<V8Debugger>,
        description: Ptr<String16>,
        skip_frame_count: i32,
    ) -> shared_ptr<Self> {
        rt::dcheck!(!debugger.is_null());
        let max_stack_size = debugger.max_call_stack_size_to_capture();
        let isolate = debugger.isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(VectorStackFrame, frames = VectorStackFrame::new());
        rt::scoped!(shared_ptr<Self>, async_parent = <shared_ptr<Self>>::new());
        rt::local!(external_parent = V8StackTraceId::construct());
        if isolate.in_context() {
            let v8_stack_trace =
                v8_debug::StackTrace::current_stack_trace(isolate, max_stack_size, STACK_TRACE_OPTIONS);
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

    pub unsafe fn construct(
        &self,
        description: Ptr<String16>,
        frames: Ptr<VectorStackFrame>,
        mut async_parent: shared_ptr<Self>,
        external_parent: Ptr<V8StackTraceId>,
    ) {
        let _async_parent = rt::guard(async_parent.p());
        self.m().m_id = 0;
        self.m().m_description = String16::new_copy(description);
        self.m().m_frames = VectorStackFrame::new_move(frames);
        self.m().m_async_parent = weak_ptr::from_shared_ptr(async_parent);
        self.m().m_external_parent = *external_parent;
    }

    pub unsafe fn build_inspector_object(
        &self,
        debugger: Ptr<V8Debugger>,
        max_async_depth: i32,
    ) -> unique_ptr<Runtime::StackTrace, default_delete<Runtime::StackTrace>> {
        build_inspector_object_common(
            debugger,
            self.m_frames.p(),
            self.m_description.p(),
            Ptr::to(&mut rt::scoped(self.m_async_parent.lock()).0),
            self.m_external_parent.p(),
            max_async_depth,
        )
    }

    pub unsafe fn store(debugger: Ptr<V8Debugger>, mut stack: shared_ptr<Self>) -> usize {
        let _stack = rt::guard(stack.p());
        if stack.m_id != 0 {
            return stack.m_id;
        }
        stack.m().m_id = debugger.store_stack_trace(shared_ptr::new_copy(stack));
        stack.m_id
    }

    pub unsafe fn description(&self) -> Ptr<String16> { self.m_description.p() }

    pub unsafe fn parent(&self) -> weak_ptr<Self> { weak_ptr::new_copy(self.m_async_parent) }

    pub unsafe fn is_empty(&self) -> bool { self.m_frames.empty() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_stack_trace_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
