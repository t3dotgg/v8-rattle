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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::gen_::src::inspector::protocol::Runtime;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallFrame, CallFrameBuilder, StackTraceBuilder, StackTraceId, StackTraceIdBuilder,
};
use crate::include::v8_debug::{StackTrace, StackTraceOptions};
use crate::include::v8_inspector::{
    StringBuffer, StringBufferVtable, StringView, V8InspectorClient, V8InspectorClientVtable, V8StackFrame,
    V8StackTrace, V8StackTraceId,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    UniquePtrAsyncStackTrace, UniquePtrCallFrameUniquePtrVector_2, UniquePtrCallFrame_2, UniquePtrDictionaryValue,
    UniquePtrStackTrace, UniquePtrStackTrace_2, UniquePtrStringBuffer, UniquePtrV8StackTrace,
    UniquePtrV8StackTraceImpl, make_unique, shared_ptr, shared_ptr_shared_ptr_default_delete, weak_ptr,
};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorCallFrame_2, VectorStackFrame, VectorV8StackFrame, VectorWasmType};
use crate::src::inspector::string_16::{String16, String16Builder, add};
use crate::src::inspector::string_util::{
    stack_trace_id_to_string, string_buffer_from, string_buffer_from_u8, to_string16, to_string_view,
};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::third_party::inspector_protocol::crdtp::json::{
    convert_cbor_to_json, convert_json_to_cbor, convert_json_to_cbor_u16,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;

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
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_source_url);
        String16::destroy(&raw mut (*this).m_function_name);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for StackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StackFrame::destroy(this) }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImplStackFrameIterator {
    pub m_current_it: __wrap_iter<*const shared_ptr<StackFrame>>,
    pub m_current_end: __wrap_iter<*const shared_ptr<StackFrame>>,
    pub m_parent: *mut AsyncStackTrace,
}

impl V8StackTraceImpl {
    pub const DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE: i32 = 200;
}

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
    pub build_inspector_object: unsafe fn(*const V8StackTraceImpl, i32) -> UniquePtrStackTrace,
    pub to_string: unsafe fn(*const V8StackTraceImpl) -> UniquePtrStringBuffer,
    pub clone: unsafe fn(*mut V8StackTraceImpl) -> UniquePtrV8StackTrace,
    pub frames: unsafe fn(*mut VectorV8StackFrame, *const V8StackTraceImpl),
}

pub static V8_STACK_TRACE_IMPL_VTABLE: rt::Const<(rt::VTable<V8StackTraceImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8StackTraceImplVtable {
            first_non_empty_source_url: V8StackTraceImpl::first_non_empty_source_url,
            is_empty: V8StackTraceImpl::is_empty,
            top_source_url: V8StackTraceImpl::top_source_url,
            top_line_number: V8StackTraceImpl::top_line_number,
            top_column_number: V8StackTraceImpl::top_column_number,
            top_script_id: V8StackTraceImpl::top_script_id,
            top_function_name: V8StackTraceImpl::top_function_name,
            is_top_script_opaque: V8StackTraceImpl::is_top_script_opaque,
            destroy: V8StackTraceImpl::destroy,
            delete: |p0| unsafe {
                V8StackTraceImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            build_inspector_object: V8StackTraceImpl::build_inspector_object,
            to_string: V8StackTraceImpl::to_string,
            clone: V8StackTraceImpl::clone,
            frames: V8StackTraceImpl::frames,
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
    pub unsafe fn destroy(this: *mut Self) {
        weak_ptr::<Self>::destroy(&raw mut (*this).m_async_parent);
        VectorStackFrame::destroy_2(&raw mut (*this).m_frames);
        String16::destroy(&raw mut (*this).m_description);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for AsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AsyncStackTrace::destroy(this) }
}

impl AsyncStackTrace {
    #[inline]
    pub unsafe fn frames(this: *const Self) -> *const VectorStackFrame { &raw const (*this).m_frames }
}

pub static ID: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"id"));

pub static DEBUGGER_ID: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"debuggerId"));

pub static SHOULD_PAUSE: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"shouldPause"));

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
    VectorStackFrame::construct(ret, frame_count as usize);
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
            <shared_ptr<StackFrame>>::assign_move(VectorStackFrame::index(ret, i as usize), a);
        }
    }
    core::mem::forget(_frames);
}

pub unsafe fn build_inspector_object_common(
    debugger: *mut V8Debugger,
    frames: *const VectorStackFrame,
    description: *const String16,
    async_parent: *const shared_ptr<AsyncStackTrace>,
    external_parent: *const V8StackTraceId,
    max_async_depth: i32,
) -> UniquePtrStackTrace_2 {
    if (*async_parent).to_bool()
        && VectorStackFrame::empty(frames)
        && String16::eq(description, AsyncStackTrace::description((*async_parent).arrow()))
    {
        return AsyncStackTrace::build_inspector_object((*async_parent).arrow(), debugger, max_async_depth);
    }
    rt::scoped!(
        UniquePtrCallFrameUniquePtrVector_2,
        inspector_frames = make_unique::<VectorCallFrame_2>(VectorCallFrame_2::new())
    );
    for frame in rt::each(VectorStackFrame::begin_const(frames).__i, VectorStackFrame::end_const(frames).__i) {
        let mut client: *mut V8InspectorClient = std::ptr::null_mut::<V8InspectorClient>();
        if !debugger.is_null() && !V8Debugger::inspector(debugger).is_null() {
            client = V8InspectorImpl::client(V8Debugger::inspector(debugger));
        }
        VectorCallFrame_2::emplace_back_13::<*mut UniquePtrCallFrame_2>(
            inspector_frames.arrow(),
            &mut rt::scoped(StackFrame::build_inspector_object((*frame).arrow(), client)).0,
        );
    }
    let mut stack_trace = StackTraceBuilder::<2>::build(StackTraceBuilder::<0>::set_call_frames(
        &mut rt::scoped(Runtime::StackTrace::create()).0,
        UniquePtrCallFrameUniquePtrVector_2::new_move(&raw mut inspector_frames),
    ));
    let _stack_trace = rt::guard(&raw mut stack_trace);
    if !String16::is_empty(description) {
        Runtime::StackTrace::set_description(stack_trace.arrow(), description);
    }
    if (*async_parent).to_bool() {
        if max_async_depth > 0 {
            Runtime::StackTrace::set_parent(
                stack_trace.arrow(),
                AsyncStackTrace::build_inspector_object((*async_parent).arrow(), debugger, max_async_depth - 1),
            );
        } else if !debugger.is_null() {
            {
                rt::temp!(t, StackTraceIdBuilder<0>);
                rt::temp!(t_2, String16);
                Runtime::StackTrace::set_parent_id(
                    stack_trace.arrow(),
                    StackTraceIdBuilder::<2>::build(StackTraceIdBuilder::<0>::set_id(
                        {
                            *t.p() = StackTraceId::create();
                            t.live()
                        },
                        {
                            stack_trace_id_to_string(
                                t_2.p(),
                                AsyncStackTrace::store(
                                    debugger,
                                    <shared_ptr<AsyncStackTrace>>::new_copy(*async_parent),
                                ),
                            );
                            t_2.live()
                        },
                    )),
                );
            }
        }
    }
    if !V8StackTraceId::is_invalid(external_parent) {
        {
            let mut t = rt::room!(V8DebuggerId);
            rt::temp!(t_2, StackTraceIdBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            Runtime::StackTrace::set_parent_id(
                stack_trace.arrow(),
                StackTraceIdBuilder::<2>::build(StackTraceIdBuilder::<2>::set_debugger_id(
                    StackTraceIdBuilder::<0>::set_id(
                        {
                            *t_2.p() = StackTraceId::create();
                            t_2.live()
                        },
                        {
                            stack_trace_id_to_string(t_3.p(), (*external_parent).id);
                            t_3.live()
                        },
                    ),
                    {
                        V8DebuggerId::to_string(t_4.p(), {
                            V8DebuggerId::construct(&raw mut t, (*external_parent).debugger_id);
                            &raw mut t
                        });
                        t_4.live()
                    },
                )),
            );
        }
    }
    core::mem::forget(_stack_trace);
    stack_trace
}

impl V8StackTraceId {
    pub unsafe fn construct(this: *mut Self) {
        (*this).id = 0;
        (*this).debugger_id = V8DebuggerId::pair(&V8DebuggerId::new());
        (*this).should_pause = false;
    }
}

impl Construct for V8StackTraceId {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { V8StackTraceId::construct(this) }
}

impl V8StackTraceId {
    pub unsafe fn construct_with_id(this: *mut Self, id: usize, debugger_id: pair<isize, isize>) {
        (*this).id = id;
        (*this).debugger_id = debugger_id;
        (*this).should_pause = false;
    }

    pub unsafe fn construct_with_id_and_should_pause(
        this: *mut Self,
        id: usize,
        debugger_id: pair<isize, isize>,
        should_pause: bool,
    ) {
        (*this).id = id;
        (*this).debugger_id = debugger_id;
        (*this).should_pause = should_pause;
    }

    pub unsafe fn construct_with_json(this: *mut Self, json: StringView) {
        (*this).id = 0;
        (*this).debugger_id = V8DebuggerId::pair(&V8DebuggerId::new());
        (*this).should_pause = false;
        if StringView::length(&raw const json) == 0 {
            return;
        }
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
        if StringView::is8_bit(&raw const json) {
            convert_json_to_cbor(
                span::<u8, *const u8>::with_first(
                    StringView::characters8(&raw const json),
                    StringView::length(&raw const json),
                ),
                &raw mut cbor,
            );
        } else {
            convert_json_to_cbor_u16(
                span::<u16, *const u16>::with_first(
                    StringView::characters16(&raw const json),
                    StringView::length(&raw const json),
                ),
                &raw mut cbor,
            );
        }
        rt::scoped!(
            UniquePtrDictionaryValue,
            dict = DictionaryValue::cast_unique_ptr(Value::parse_binary(
                VectorWasmType::data(&raw mut cbor),
                VectorWasmType::size(&raw const cbor)
            ))
        );
        if !dict.to_bool() {
            return;
        }
        rt::object!(s = String16::construct());
        if {
            rt::temp!(t, String16);
            !DictionaryValue::get_string(
                dict.arrow(),
                {
                    String16::construct_from_str(t.p(), ID.p() as *const i8);
                    t.live()
                },
                s,
            )
        } {
            return;
        }
        let mut is_ok = false;
        let parsed_id = String16::to_integer64(s, &raw mut is_ok);
        if !is_ok || parsed_id == 0 {
            return;
        }
        if {
            rt::temp!(t, String16);
            !DictionaryValue::get_string(
                dict.arrow(),
                {
                    String16::construct_from_str(t.p(), DEBUGGER_ID.p() as *const i8);
                    t.live()
                },
                s,
            )
        } {
            return;
        }
        rt::local!(debugger_id = V8DebuggerId::construct_from_string16(s));
        if !V8DebuggerId::is_valid(debugger_id) {
            return;
        }
        if {
            rt::temp!(t, String16);
            !DictionaryValue::get_boolean(
                dict.arrow(),
                {
                    String16::construct_from_str(t.p(), SHOULD_PAUSE.p() as *const i8);
                    t.live()
                },
                &raw mut (*this).should_pause,
            )
        } {
            return;
        }
        (*this).id = parsed_id as usize;
        pair::<isize, isize>::assign_move(&raw mut (*this).debugger_id, &mut V8DebuggerId::pair(debugger_id));
    }

    pub unsafe fn is_invalid(this: *const Self) -> bool { (*this).id == 0 }

    pub unsafe fn to_string(this: *mut Self) -> UniquePtrStringBuffer {
        if Self::is_invalid(this) {
            return UniquePtrStringBuffer::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(UniquePtrDictionaryValue, dict = DictionaryValue::create());
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            DictionaryValue::set_string(
                dict.arrow(),
                {
                    String16::construct_from_str(t.p(), ID.p() as *const i8);
                    t.live()
                },
                {
                    String16::from_integer64(t_2.p(), (*this).id as isize);
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!(V8DebuggerId);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            DictionaryValue::set_string(
                dict.arrow(),
                {
                    String16::construct_from_str(t_2.p(), DEBUGGER_ID.p() as *const i8);
                    t_2.live()
                },
                {
                    V8DebuggerId::to_string(t_3.p(), {
                        V8DebuggerId::construct(&raw mut t, (*this).debugger_id);
                        &raw mut t
                    });
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                dict.arrow(),
                {
                    String16::construct_from_str(t.p(), SHOULD_PAUSE.p() as *const i8);
                    t.live()
                },
                (*this).should_pause,
            );
        }
        rt::scoped!(VectorWasmType, json = VectorWasmType::new());
        {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), dict.arrow() as *const Serializable);
            convert_cbor_to_json(span_from_vector::<u8>(t.live()), &raw mut json);
        }
        string_buffer_from_u8(&mut rt::scoped(VectorWasmType::new_move(&raw mut json)).0)
    }
}

impl StackFrame {
    pub unsafe fn construct(
        this: *mut Self,
        function_name: *mut String16,
        script_id: i32,
        source_url: *mut String16,
        line_number: i32,
        column_number: i32,
        has_source_url_comment: bool,
        is_script_opaque: bool,
    ) {
        String16::construct_move(&raw mut (*this).m_function_name, function_name);
        (*this).m_script_id = script_id;
        String16::construct_move(&raw mut (*this).m_source_url, source_url);
        (*this).m_line_number = line_number;
        (*this).m_column_number = column_number;
        (*this).m_has_source_url_comment = has_source_url_comment;
        (*this).m_is_script_opaque = is_script_opaque;
    }

    pub unsafe fn function_name(this: *const Self) -> *const String16 { &raw const (*this).m_function_name }

    pub unsafe fn script_id(this: *const Self) -> i32 { (*this).m_script_id }

    pub unsafe fn source_url(this: *const Self) -> *const String16 { &raw const (*this).m_source_url }

    /// 0-based.
    pub unsafe fn line_number(this: *const Self) -> i32 { (*this).m_line_number }

    /// 0-based.
    pub unsafe fn column_number(this: *const Self) -> i32 { (*this).m_column_number }

    pub unsafe fn is_script_opaque(this: *const Self) -> bool { (*this).m_is_script_opaque }

    pub unsafe fn build_inspector_object(this: *const Self, client: *mut V8InspectorClient) -> UniquePtrCallFrame_2 {
        rt::object!(frame_url = String16::construct());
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
            String16::assign(frame_url, &raw const (*this).m_source_url);
        }
        if !client.is_null() && !(*this).m_has_source_url_comment && String16::length(frame_url) > 0 {
            rt::scoped!(
                UniquePtrStringBuffer,
                url = ((**(client as *const *const V8InspectorClientVtable)).resource_name_to_url)(
                    client,
                    &to_string_view(&raw const (*this).m_source_url)
                )
            );
            if url.to_bool() {
                {
                    let mut t = rt::room!(StringView);
                    rt::temp!(t_2, String16);
                    to_string16(t_2.p(), {
                        let object = url.arrow() as *const StringBuffer;
                        t = ((**(object as *const *const StringBufferVtable)).string)(object);
                        &raw const t
                    });
                    String16::assign_move(frame_url, t_2.live());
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
                        frame_url,
                    ),
                    (*this).m_line_number,
                ),
                (*this).m_column_number,
            ))
        }
    }

    pub unsafe fn is_equal(this: *const Self, frame: *mut Self) -> bool {
        (*this).m_script_id == (*frame).m_script_id
            && (*this).m_line_number == (*frame).m_line_number
            && (*this).m_column_number == (*frame).m_column_number
    }
}

impl V8StackTraceImpl {
    pub unsafe fn create(
        debugger: *mut V8Debugger,
        v8_stack_trace: Local<StackTrace>,
        max_stack_size: i32,
    ) -> UniquePtrV8StackTraceImpl {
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
            return UniquePtrV8StackTraceImpl::new();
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
            UniquePtrV8StackTraceImpl::with_p(p)
        }
    }

    pub unsafe fn capture(debugger: *mut V8Debugger, max_stack_size: i32) -> UniquePtrV8StackTraceImpl {
        let isolate = V8Debugger::isolate(debugger);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut v8_stack_trace = Local::<StackTrace>::new();
        if Isolate::in_context(isolate) {
            v8_stack_trace = StackTrace::current_stack_trace(isolate, max_stack_size, STACK_TRACE_OPTIONS);
        }
        Self::create(debugger, v8_stack_trace, max_stack_size)
    }

    pub unsafe fn construct(
        this: *mut Self,
        frames: *mut VectorStackFrame,
        max_async_depth: i32,
        mut async_parent: shared_ptr<AsyncStackTrace>,
        external_parent: *const V8StackTraceId,
    ) {
        let _async_parent = rt::guard(&raw mut async_parent);
        *(this as *mut V8StackTrace) = V8StackTrace::new();
        (*this).base.vptr = &raw const V8_STACK_TRACE_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_frames = VectorStackFrame::new_move(frames);
        (*this).m_max_async_depth = max_async_depth;
        (*this).m_async_parent = weak_ptr::<AsyncStackTrace>::from_shared_ptr(async_parent);
        (*this).m_external_parent = *external_parent;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const V8_STACK_TRACE_IMPL_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr::<AsyncStackTrace>::destroy(&raw mut (*this).m_async_parent);
        VectorStackFrame::destroy_2(&raw mut (*this).m_frames);
        V8StackTrace::destroy(this as *mut V8StackTrace);
    }

    /// V8StackTrace implementation.
    /// This method drops the async stack trace.
    pub unsafe fn clone(this: *mut Self) -> UniquePtrV8StackTrace {
        rt::local!(t, V8StackTraceId);
        rt::temp!(t_2, VectorStackFrame);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        VectorStackFrame::construct_copy_vector_7(t_2.p(), &raw const (*this).m_frames);
        Self::construct(p, t_2.live(), 0, <shared_ptr<AsyncStackTrace>>::new(), {
            V8StackTraceId::construct(t);
            t
        });
        UniquePtrV8StackTrace::with_p(p as *mut V8StackTrace)
    }

    pub unsafe fn first_non_empty_source_url(this: *const Self) -> StringView {
        rt::local!(current = V8StackTraceImplStackFrameIterator::construct(this));
        while !V8StackTraceImplStackFrameIterator::done(current) {
            if String16::length(StackFrame::source_url(V8StackTraceImplStackFrameIterator::frame(current))) != 0 {
                return to_string_view(StackFrame::source_url(V8StackTraceImplStackFrameIterator::frame(current)));
            }
            V8StackTraceImplStackFrameIterator::next(current);
        }
        StringView::new()
    }

    pub unsafe fn is_empty(this: *const Self) -> bool { VectorStackFrame::empty(&raw const (*this).m_frames) }

    pub unsafe fn top_source_url(this: *const Self) -> StringView {
        to_string_view(StackFrame::source_url((*VectorStackFrame::index_const(&raw const (*this).m_frames, 0)).arrow()))
    }

    /// 1-based.
    pub unsafe fn top_line_number(this: *const Self) -> i32 {
        StackFrame::line_number((*VectorStackFrame::index_const(&raw const (*this).m_frames, 0)).arrow())
            .wrapping_add(1)
    }

    /// 1-based.
    pub unsafe fn top_column_number(this: *const Self) -> i32 {
        StackFrame::column_number((*VectorStackFrame::index_const(&raw const (*this).m_frames, 0)).arrow())
            .wrapping_add(1)
    }

    pub unsafe fn top_script_id(this: *const Self) -> i32 {
        StackFrame::script_id((*VectorStackFrame::index_const(&raw const (*this).m_frames, 0)).arrow())
    }

    pub unsafe fn top_function_name(this: *const Self) -> StringView {
        to_string_view(StackFrame::function_name(
            (*VectorStackFrame::index_const(&raw const (*this).m_frames, 0)).arrow(),
        ))
    }

    pub unsafe fn is_top_script_opaque(this: *const Self) -> bool {
        StackFrame::is_script_opaque((*VectorStackFrame::index_const(&raw const (*this).m_frames, 0)).arrow())
    }

    pub unsafe fn frames(ret: *mut VectorV8StackFrame, this: *const Self) {
        *ret = VectorV8StackFrame::new();
        let _ret = rt::guard(ret);
        VectorV8StackFrame::reserve(ret, VectorStackFrame::size(&raw const (*this).m_frames));
        for frame in rt::each(
            VectorStackFrame::begin_const(&raw const (*this).m_frames).__i,
            VectorStackFrame::end_const(&raw const (*this).m_frames).__i,
        ) {
            if (*frame).to_bool() {
                VectorV8StackFrame::emplace_back_move(
                    ret,
                    &mut V8StackFrame {
                        source_url: to_string_view(StackFrame::source_url((*frame).arrow())),
                        function_name: to_string_view(StackFrame::function_name((*frame).arrow())),
                        line_number: StackFrame::line_number((*frame).arrow()).wrapping_add(1),
                        column_number: StackFrame::column_number((*frame).arrow()).wrapping_add(1),
                        script_id: StackFrame::script_id((*frame).arrow()),
                    },
                );
            }
        }
        core::mem::forget(_ret);
    }

    pub unsafe fn build_inspector_object_impl(this: *const Self, debugger: *mut V8Debugger) -> UniquePtrStackTrace_2 {
        Self::build_inspector_object_impl_with_max_async_depth(this, debugger, (*this).m_max_async_depth)
    }

    pub unsafe fn build_inspector_object_impl_with_max_async_depth(
        this: *const Self,
        debugger: *mut V8Debugger,
        max_async_depth: i32,
    ) -> UniquePtrStackTrace_2 {
        rt::temp!(t, String16);
        rt::temp!(t_2, shared_ptr<AsyncStackTrace>);
        String16::construct(t.p());
        build_inspector_object_common(
            debugger,
            &raw const (*this).m_frames,
            t.live(),
            {
                *t_2.p() = weak_ptr::<AsyncStackTrace>::lock(&raw const (*this).m_async_parent);
                t_2.live()
            },
            &raw const (*this).m_external_parent,
            max_async_depth,
        )
    }

    pub unsafe fn build_inspector_object(this: *const Self, max_async_depth: i32) -> UniquePtrStackTrace {
        UniquePtrStackTrace::from_unique_ptr_stack_trace(
            &mut rt::scoped(Self::build_inspector_object_impl_with_max_async_depth(
                this,
                std::ptr::null_mut::<V8Debugger>(),
                max_async_depth.min((*this).m_max_async_depth),
            ))
            .0,
        )
    }

    pub unsafe fn to_string(this: *const Self) -> UniquePtrStringBuffer {
        rt::object!(stack_trace = String16Builder::construct());
        let mut i: usize = 0;
        while i < VectorStackFrame::size(&raw const (*this).m_frames) {
            let frame = (*VectorStackFrame::index_const(&raw const (*this).m_frames, i)).deref() as *const StackFrame;
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                add(t_2.p(), c"\n    at ".as_ptr(), {
                    if String16::length(StackFrame::function_name(frame)) != 0 {
                        String16::construct_copy(t.p(), StackFrame::function_name(frame));
                    } else {
                        String16::construct_from_str(t.p(), c"(anonymous function)".as_ptr());
                    }
                    t.live()
                });
                String16Builder::append(stack_trace, t_2.live());
            }
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c" (".as_ptr());
                String16Builder::append(stack_trace, t.live());
            }
            String16Builder::append(stack_trace, StackFrame::source_url(frame));
            String16Builder::append_i8(stack_trace, b':' as i8);
            {
                rt::temp!(t, String16);
                String16::from_integer(t.p(), StackFrame::line_number(frame).wrapping_add(1));
                String16Builder::append(stack_trace, t.live());
            }
            String16Builder::append_i8(stack_trace, b':' as i8);
            {
                rt::temp!(t, String16);
                String16::from_integer(t.p(), StackFrame::column_number(frame).wrapping_add(1));
                String16Builder::append(stack_trace, t.live());
            }
            String16Builder::append_i8(stack_trace, b')' as i8);
            i += 1;
        }
        {
            rt::temp!(t, String16);
            String16Builder::to_string(t.p(), stack_trace);
            string_buffer_from(t.live())
        }
    }

    pub unsafe fn is_equal_ignoring_top_frame(this: *const Self, stack_trace: *mut Self) -> bool {
        rt::local!(current = V8StackTraceImplStackFrameIterator::construct(this));
        rt::local!(target = V8StackTraceImplStackFrameIterator::construct(stack_trace));
        V8StackTraceImplStackFrameIterator::next(current);
        V8StackTraceImplStackFrameIterator::next(target);
        while !V8StackTraceImplStackFrameIterator::done(current) && !V8StackTraceImplStackFrameIterator::done(target) {
            if !StackFrame::is_equal(
                V8StackTraceImplStackFrameIterator::frame(current),
                V8StackTraceImplStackFrameIterator::frame(target),
            ) {
                return false;
            }
            V8StackTraceImplStackFrameIterator::next(current);
            V8StackTraceImplStackFrameIterator::next(target);
        }
        V8StackTraceImplStackFrameIterator::done(current) == V8StackTraceImplStackFrameIterator::done(target)
    }
}

impl V8StackTraceImplStackFrameIterator {
    pub unsafe fn construct(this: *mut Self, stack_trace: *const V8StackTraceImpl) {
        (*this).m_current_it = VectorStackFrame::begin_const(&raw const (*stack_trace).m_frames);
        (*this).m_current_end = VectorStackFrame::end_const(&raw const (*stack_trace).m_frames);
        (*this).m_parent =
            { rt::scoped(weak_ptr::<AsyncStackTrace>::lock(&raw const (*stack_trace).m_async_parent)).0.get() };
    }

    pub unsafe fn next(this: *mut Self) {
        if eq_wrap_iter_wrap_iter::<shared_ptr<StackFrame>>((*this).m_current_it, (*this).m_current_end) {
            return;
        }
        __wrap_iter::<*const shared_ptr<StackFrame>>::inc(&raw mut (*this).m_current_it);
        while eq_wrap_iter_wrap_iter::<shared_ptr<StackFrame>>((*this).m_current_it, (*this).m_current_end)
            && !(*this).m_parent.is_null()
        {
            let frames = AsyncStackTrace::frames((*this).m_parent);
            (*this).m_current_it = VectorStackFrame::begin_const(frames);
            (*this).m_current_end = VectorStackFrame::end_const(frames);
            (*this).m_parent =
                rt::scoped(weak_ptr::<AsyncStackTrace>::lock(&rt::scoped(AsyncStackTrace::parent((*this).m_parent)).0))
                    .0
                    .get();
        }
    }

    pub unsafe fn done(this: *mut Self) -> bool {
        eq_wrap_iter_wrap_iter::<shared_ptr<StackFrame>>((*this).m_current_it, (*this).m_current_end)
    }

    pub unsafe fn frame(this: *mut Self) -> *mut StackFrame { (*(*this).m_current_it.arrow()).get() }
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
                    __wrap_iter::<*const shared_ptr<StackFrame>>::from_ptr(VectorStackFrame::begin(&raw mut frames)),
                    __wrap_iter::<*const shared_ptr<StackFrame>>::from_ptr(
                        VectorStackFrame::begin(&raw mut frames).add(to_skip as isize),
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
            <shared_ptr<Self>>::with_p::<UniquePtrAsyncStackTrace, Self, shared_ptr_shared_ptr_default_delete<Self, Self>>(
                p,
            )
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        description: *const String16,
        frames: *mut VectorStackFrame,
        mut async_parent: shared_ptr<Self>,
        external_parent: *const V8StackTraceId,
    ) {
        let _async_parent = rt::guard(&raw mut async_parent);
        (*this).m_id = 0;
        String16::construct_copy(&raw mut (*this).m_description, description);
        (*this).m_frames = VectorStackFrame::new_move(frames);
        (*this).m_async_parent = weak_ptr::<Self>::from_shared_ptr(async_parent);
        (*this).m_external_parent = *external_parent;
    }

    pub unsafe fn build_inspector_object(
        this: *const Self,
        debugger: *mut V8Debugger,
        max_async_depth: i32,
    ) -> UniquePtrStackTrace_2 {
        build_inspector_object_common(
            debugger,
            &raw const (*this).m_frames,
            &raw const (*this).m_description,
            &rt::scoped(weak_ptr::<Self>::lock(&raw const (*this).m_async_parent)).0,
            &raw const (*this).m_external_parent,
            max_async_depth,
        )
    }

    pub unsafe fn store(debugger: *mut V8Debugger, mut stack: shared_ptr<Self>) -> usize {
        let _stack = rt::guard(&raw mut stack);
        if (*stack.arrow()).m_id != 0 {
            return (*stack.arrow()).m_id;
        }
        (*stack.arrow()).m_id = V8Debugger::store_stack_trace(debugger, <shared_ptr<Self>>::new_copy(stack));
        (*stack.arrow()).m_id
    }

    pub unsafe fn description(this: *const Self) -> *const String16 { &raw const (*this).m_description }

    pub unsafe fn parent(this: *const Self) -> weak_ptr<Self> { weak_ptr::new_copy((*this).m_async_parent) }

    pub unsafe fn is_empty(this: *const Self) -> bool { VectorStackFrame::empty(&raw const (*this).m_frames) }
}
