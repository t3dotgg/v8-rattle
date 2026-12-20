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

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallFrame, CallFrame_CallFrameBuilder_0, CallFrame_CallFrameBuilder_14, CallFrame_CallFrameBuilder_2,
    CallFrame_CallFrameBuilder_30, CallFrame_CallFrameBuilder_6, CallFrame_CallFrameBuilder_62, StackTraceId,
    StackTraceId_StackTraceIdBuilder_0, StackTraceId_StackTraceIdBuilder_2, StackTrace_StackTraceBuilder_0,
    StackTrace_StackTraceBuilder_2,
};
use crate::include::v8_debug::{StackTrace, StackTrace_StackTraceOptions};
use crate::include::v8_inspector::{
    StringBuffer, StringBuffer_vtable, StringView, V8InspectorClient, V8InspectorClient_vtable, V8StackFrame,
    V8StackTrace, V8StackTraceId,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local_StackTrace};
use crate::lib::__memory::shared_ptr::{shared_ptr_AsyncStackTrace, shared_ptr_StackFrame, weak_ptr_AsyncStackTrace};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_shared_ptr_StackFrame_ptr, op_eq___wrap_iter_const_shared_ptr_StackFrame_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_vector_unique_ptr_CallFrame_0_712_275ff, __Cr_unique_ptr_CallFrame_2b440,
    __Cr_unique_ptr_StackTrace_d8333, __Cr_unique_ptr_StackTrace_df7a0,
    __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78, unique_ptr_StringBuffer, unique_ptr_V8StackTrace,
    unique_ptr_V8StackTraceImpl,
};
use crate::src::copies::lib::__utility::pair::pair_isize_isize;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_unique_ptr_CallFrame_bff3d, vector_V8StackFrame, vector_shared_ptr_StackFrame, vector_u8,
};
use crate::src::copies::lib::span::{span_const_u16, span_const_u8};
use crate::src::inspector::string_16::{String16, String16Builder, op_add};
use crate::src::inspector::string_util::{
    StringBufferFrom, StringBufferFrom_vector_u8, stackTraceIdToString, toString16, toStringView,
};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::third_party::inspector_protocol::crdtp::json::{
    ConvertCBORToJSON_vector_u8_ptr, ConvertJSONToCBOR, ConvertJSONToCBOR_span_const_u16,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom_vector_u8_void;

pub static kId: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"id"));

pub static kDebuggerId: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"debuggerId"));

pub static kShouldPause: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"shouldPause"));

pub const stackTraceOptions: StackTrace_StackTraceOptions =
    StackTrace::kDetailed | StackTrace::kExposeFramesAcrossSecurityOrigins;

pub unsafe fn toFramesVector(
    ret: *mut vector_shared_ptr_StackFrame,
    debugger: *mut V8Debugger,
    v8StackTrace: Local_StackTrace,
    maxStackSize: i32,
) {
    let frameCount: i32 =
        StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const v8StackTrace)).min(maxStackSize);
    vector_shared_ptr_StackFrame::ctor(ret, frameCount as usize);
    let _frames = rt::guard(ret);
    for i in 0..frameCount {
        {
            rt::temp!(t_2, shared_ptr_StackFrame);
            *t_2.p() = V8Debugger::symbolize(
                debugger,
                StackTrace::GetFrame(
                    Local_StackTrace::op_arrow(&raw const v8StackTrace),
                    V8Debugger::isolate(debugger),
                    i as u32,
                ),
            );
            let a_1 = t_2.live();
            shared_ptr_StackFrame::op_assign(vector_shared_ptr_StackFrame::op_index(ret, i as usize), a_1)
        };
    }
    _frames.forget();
}

pub unsafe fn buildInspectorObjectCommon(
    debugger: *mut V8Debugger,
    frames: *const vector_shared_ptr_StackFrame,
    description: *const String16,
    asyncParent: *const shared_ptr_AsyncStackTrace,
    externalParent: *const V8StackTraceId,
    maxAsyncDepth: i32,
) -> __Cr_unique_ptr_StackTrace_d8333 {
    if (*asyncParent).to_bool()
        && vector_shared_ptr_StackFrame::empty(frames)
        && String16::op_eq(description, AsyncStackTrace::description((*asyncParent).op_arrow()))
    {
        return AsyncStackTrace::buildInspectorObject((*asyncParent).op_arrow(), debugger, maxAsyncDepth);
    }
    let mut inspectorFrames = __Cr_make_unique_vector_unique_ptr_CallFrame_0_712_275ff();
    let _inspectorFrames = rt::guard(&raw mut inspectorFrames);
    for frame in
        rt::each(vector_shared_ptr_StackFrame::begin_const(frames).__i_, vector_shared_ptr_StackFrame::end(frames).__i_)
    {
        let mut client: *mut V8InspectorClient = std::ptr::null_mut::<V8InspectorClient>();
        if !debugger.is_null() && !V8Debugger::inspector(debugger).is_null() {
            client = V8InspectorImpl::client(V8Debugger::inspector(debugger));
        }
        __Cr_vector_unique_ptr_CallFrame_bff3d::emplace_back_unique_ptr_CallFrame(
            inspectorFrames.op_arrow(),
            &mut rt::scoped(StackFrame::buildInspectorObject((*frame).op_arrow(), client)).0,
        );
    }
    let mut stackTrace = StackTrace_StackTraceBuilder_2::build(StackTrace_StackTraceBuilder_0::setCallFrames(
        &mut rt::scoped(crate::gen_::src::inspector::protocol::Runtime::StackTrace::create()).0,
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::new(&raw mut inspectorFrames),
    ));
    let _stackTrace = rt::guard(&raw mut stackTrace);
    if !String16::isEmpty(description) {
        crate::gen_::src::inspector::protocol::Runtime::StackTrace::setDescription(stackTrace.op_arrow(), description);
    }
    if (*asyncParent).to_bool() {
        if maxAsyncDepth > 0 {
            crate::gen_::src::inspector::protocol::Runtime::StackTrace::setParent(
                stackTrace.op_arrow(),
                AsyncStackTrace::buildInspectorObject(
                    (*asyncParent).op_arrow(),
                    debugger,
                    maxAsyncDepth.wrapping_sub(1),
                ),
            );
        } else if !debugger.is_null() {
            {
                rt::temp!(t_2, StackTraceId_StackTraceIdBuilder_0);
                rt::temp!(t_1, String16);
                crate::gen_::src::inspector::protocol::Runtime::StackTrace::setParentId(
                    stackTrace.op_arrow(),
                    StackTraceId_StackTraceIdBuilder_2::build(StackTraceId_StackTraceIdBuilder_0::setId(
                        {
                            *t_2.p() = StackTraceId::create();
                            t_2.live()
                        },
                        {
                            stackTraceIdToString(
                                t_1.p(),
                                AsyncStackTrace::store(
                                    debugger,
                                    shared_ptr_AsyncStackTrace::__Cr_new_shared_ptr_AsyncStackTrace_ref_93f5e(
                                        *asyncParent,
                                    ),
                                ),
                            );
                            t_1.live()
                        },
                    )),
                );
            }
        }
    }
    if !V8StackTraceId::IsInvalid(externalParent) {
        {
            let mut t_5 = rt::room!(V8DebuggerId);
            rt::temp!(t_6, StackTraceId_StackTraceIdBuilder_0);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            crate::gen_::src::inspector::protocol::Runtime::StackTrace::setParentId(
                stackTrace.op_arrow(),
                StackTraceId_StackTraceIdBuilder_2::build(StackTraceId_StackTraceIdBuilder_2::setDebuggerId(
                    StackTraceId_StackTraceIdBuilder_0::setId(
                        {
                            *t_6.p() = StackTraceId::create();
                            t_6.live()
                        },
                        {
                            stackTraceIdToString(t_3.p(), (*externalParent).id);
                            t_3.live()
                        },
                    ),
                    {
                        V8DebuggerId::toString(t_4.p(), {
                            V8DebuggerId::ctor_pair_isize_isize(&raw mut t_5, (*externalParent).debugger_id);
                            &raw mut t_5
                        });
                        t_4.live()
                    },
                )),
            );
        }
    }
    _stackTrace.forget();
    stackTrace
}

impl V8StackTraceId {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).id = 0;
        (*this).debugger_id = V8DebuggerId::pair(&V8DebuggerId::new());
        (*this).should_pause = false;
    }

    pub unsafe fn ctor_usize_pair_isize_isize(this: *mut Self, id: usize, debugger_id: pair_isize_isize) {
        (*this).id = id;
        (*this).debugger_id = debugger_id;
        (*this).should_pause = false;
    }

    pub unsafe fn ctor_usize_pair_isize_isize_bool(
        this: *mut Self,
        id: usize,
        debugger_id: pair_isize_isize,
        should_pause: bool,
    ) {
        (*this).id = id;
        (*this).debugger_id = debugger_id;
        (*this).should_pause = should_pause;
    }

    pub unsafe fn ctor_StringView(this: *mut Self, json: StringView) {
        (*this).id = 0;
        (*this).debugger_id = V8DebuggerId::pair(&V8DebuggerId::new());
        (*this).should_pause = false;
        if StringView::length(&raw const json) == 0 {
            return;
        }
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        if StringView::is8Bit(&raw const json) {
            ConvertJSONToCBOR(
                span_const_u8::new_const_u8_ptr(
                    StringView::characters8(&raw const json),
                    StringView::length(&raw const json),
                ),
                &raw mut cbor,
            );
        } else {
            ConvertJSONToCBOR_span_const_u16(
                span_const_u16::new_const_u16_ptr(
                    StringView::characters16(&raw const json),
                    StringView::length(&raw const json),
                ),
                &raw mut cbor,
            );
        }
        let mut dict = DictionaryValue::cast_unique_ptr_Value(Value::parseBinary(
            vector_u8::data(&raw mut cbor),
            vector_u8::size(&raw const cbor),
        ));
        let _dict = rt::guard(&raw mut dict);
        if !dict.to_bool() {
            return;
        }
        let mut s = rt::room!(String16);
        String16::ctor(&raw mut s);
        let _s = rt::guard(&raw mut s);
        if {
            rt::temp!(t_1, String16);
            !DictionaryValue::getString(
                dict.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_1.p(), kId.p() as *const i8);
                    t_1.live()
                },
                &raw mut s,
            )
        } {
            return;
        }
        let mut isOk: bool = false;
        let parsedId = String16::toInteger64(&raw const s, &raw mut isOk);
        if !isOk || parsedId == 0 {
            return;
        }
        if {
            rt::temp!(t_2, String16);
            !DictionaryValue::getString(
                dict.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_2.p(), kDebuggerId.p() as *const i8);
                    t_2.live()
                },
                &raw mut s,
            )
        } {
            return;
        }
        let mut debuggerId = rt::room!(V8DebuggerId);
        V8DebuggerId::ctor(&raw mut debuggerId, &raw const s);
        if !V8DebuggerId::isValid(&raw const debuggerId) {
            return;
        }
        if {
            rt::temp!(t_3, String16);
            !DictionaryValue::getBoolean(
                dict.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_3.p(), kShouldPause.p() as *const i8);
                    t_3.live()
                },
                &raw mut (*this).should_pause,
            )
        } {
            return;
        }
        (*this).id = parsedId as usize;
        pair_isize_isize::__Cr_op_assign_pair_isize_isize_ref_90f9e(
            &raw mut (*this).debugger_id,
            &mut V8DebuggerId::pair(&raw const debuggerId),
        );
    }

    pub unsafe fn IsInvalid(this: *const Self) -> bool { (*this).id == 0 }

    pub unsafe fn ToString(this: *mut Self) -> unique_ptr_StringBuffer {
        if Self::IsInvalid(this) {
            return unique_ptr_StringBuffer::new_default_delete_StringBuffer_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        let mut dict = DictionaryValue::create();
        let _dict = rt::guard(&raw mut dict);
        {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            DictionaryValue::setString(
                dict.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_1.p(), kId.p() as *const i8);
                    t_1.live()
                },
                {
                    String16::fromInteger64(t_2.p(), (*this).id as isize);
                    t_2.live()
                },
            );
        }
        {
            let mut t_5 = rt::room!(V8DebuggerId);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            DictionaryValue::setString(
                dict.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_3.p(), kDebuggerId.p() as *const i8);
                    t_3.live()
                },
                {
                    V8DebuggerId::toString(t_4.p(), {
                        V8DebuggerId::ctor_pair_isize_isize(&raw mut t_5, (*this).debugger_id);
                        &raw mut t_5
                    });
                    t_4.live()
                },
            );
        }
        {
            rt::temp!(t_6, String16);
            DictionaryValue::setBoolean(
                dict.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_6.p(), kShouldPause.p() as *const i8);
                    t_6.live()
                },
                (*this).should_pause,
            );
        }
        let mut json = vector_u8::new();
        let _json = rt::guard(&raw mut json);
        {
            rt::temp!(t_7, vector_u8);
            Serializable::Serialize(t_7.p(), dict.op_arrow() as *const Serializable);
            ConvertCBORToJSON_vector_u8_ptr(SpanFrom_vector_u8_void(t_7.live()), &raw mut json)
        };
        StringBufferFrom_vector_u8(&mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut json)).0)
    }
}

impl StackFrame {
    pub unsafe fn ctor(
        this: *mut Self,
        functionName: *mut String16,
        scriptId: i32,
        sourceURL: *mut String16,
        lineNumber: i32,
        columnNumber: i32,
        hasSourceURLComment: bool,
        isScriptOpaque: bool,
    ) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).m_functionName, functionName);
        (*this).m_scriptId = scriptId;
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).m_sourceURL, sourceURL);
        (*this).m_lineNumber = lineNumber;
        (*this).m_columnNumber = columnNumber;
        (*this).m_hasSourceURLComment = hasSourceURLComment;
        (*this).m_isScriptOpaque = isScriptOpaque;
    }

    pub unsafe fn functionName(this: *const Self) -> *const String16 { &raw const (*this).m_functionName }

    pub unsafe fn scriptId(this: *const Self) -> i32 { (*this).m_scriptId }

    pub unsafe fn sourceURL(this: *const Self) -> *const String16 { &raw const (*this).m_sourceURL }

    pub unsafe fn lineNumber(this: *const Self) -> i32 { (*this).m_lineNumber }

    pub unsafe fn columnNumber(this: *const Self) -> i32 { (*this).m_columnNumber }

    pub unsafe fn isScriptOpaque(this: *const Self) -> bool { (*this).m_isScriptOpaque }

    pub unsafe fn buildInspectorObject(
        this: *const Self,
        client: *mut V8InspectorClient,
    ) -> __Cr_unique_ptr_CallFrame_2b440 {
        let mut frameUrl = rt::room!(String16);
        String16::ctor(&raw mut frameUrl);
        let _frameUrl = rt::guard(&raw mut frameUrl);
        let dataURIPrefix: *const i8 = c"data:".as_ptr();
        if {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            String16::substring(t_1.p(), &raw const (*this).m_sourceURL, 0, rt::strlen(dataURIPrefix));
            String16::op_ne(t_1.live(), {
                String16::ctor_i8_ptr(t_2.p(), dataURIPrefix);
                t_2.live()
            })
        } {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut frameUrl, &raw const (*this).m_sourceURL);
        }
        if !client.is_null() && !(*this).m_hasSourceURLComment && String16::length(&raw const frameUrl) > 0 {
            let mut url: unique_ptr_StringBuffer = ((**(client as *const *const V8InspectorClient_vtable))
                .resourceNameToUrl)(
                client, &toStringView(&raw const (*this).m_sourceURL)
            );
            let _url = rt::guard(&raw mut url);
            if url.to_bool() {
                {
                    let mut t_5 = rt::room!(StringView);
                    rt::temp!(t_3, String16);
                    toString16(t_3.p(), {
                        let this_4 = url.op_arrow() as *const StringBuffer;
                        t_5 = ((**(this_4 as *const *const StringBuffer_vtable)).string)(this_4);
                        &raw const t_5
                    });
                    String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut frameUrl, t_3.live())
                };
            }
        }
        {
            rt::temp!(t_7, CallFrame_CallFrameBuilder_0);
            rt::temp!(t_6, String16);
            *t_7.p() = CallFrame::create();
            CallFrame_CallFrameBuilder_62::build(CallFrame_CallFrameBuilder_30::setColumnNumber(
                CallFrame_CallFrameBuilder_14::setLineNumber(
                    CallFrame_CallFrameBuilder_6::setUrl(
                        CallFrame_CallFrameBuilder_2::setScriptId(
                            CallFrame_CallFrameBuilder_0::setFunctionName(
                                t_7.live(),
                                &raw const (*this).m_functionName,
                            ),
                            {
                                String16::fromInteger(t_6.p(), (*this).m_scriptId);
                                t_6.live()
                            },
                        ),
                        &raw const frameUrl,
                    ),
                    (*this).m_lineNumber,
                ),
                (*this).m_columnNumber,
            ))
        }
    }

    pub unsafe fn isEqual(this: *const Self, frame: *mut Self) -> bool {
        (*this).m_scriptId == (*frame).m_scriptId
            && (*this).m_lineNumber == (*frame).m_lineNumber
            && (*this).m_columnNumber == (*frame).m_columnNumber
    }
}

impl V8StackTraceImpl {
    // static
    pub unsafe fn create(
        debugger: *mut V8Debugger,
        v8StackTrace: Local_StackTrace,
        maxStackSize: i32,
    ) -> unique_ptr_V8StackTraceImpl {
        let isolate = V8Debugger::isolate(debugger);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut frames = vector_shared_ptr_StackFrame::new();
        let _frames = rt::guard(&raw mut frames);
        if !v8StackTrace.base.base.IsEmpty()
            && StackTrace::GetFrameCount(Local_StackTrace::op_arrow(&raw const v8StackTrace)) != 0
        {
            {
                rt::temp!(t_1, vector_shared_ptr_StackFrame);
                toFramesVector(t_1.p(), debugger, v8StackTrace, maxStackSize);
                vector_shared_ptr_StackFrame::op_assign(&raw mut frames, t_1.live())
            };
        }
        let maxAsyncDepth = V8Debugger::maxAsyncCallChainDepth(debugger);
        let mut asyncParent = shared_ptr_AsyncStackTrace::new();
        let _asyncParent = rt::guard(&raw mut asyncParent);
        let mut externalParent = rt::room!(V8StackTraceId);
        V8StackTraceId::ctor(&raw mut externalParent);
        if !v8StackTrace.base.base.IsEmpty() {
            V8Debugger::asyncParentFor(
                debugger,
                StackTrace::GetID(Local_StackTrace::op_arrow(&raw const v8StackTrace)),
                &raw mut asyncParent,
                &raw mut externalParent,
            );
        }
        if vector_shared_ptr_StackFrame::empty(&raw const frames)
            && !asyncParent.to_bool()
            && V8StackTraceId::IsInvalid(&raw const externalParent)
        {
            return unique_ptr_V8StackTraceImpl::new_8f04();
        }
        {
            rt::temp!(t_3, vector_shared_ptr_StackFrame);
            let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
            *t_3.p() = vector_shared_ptr_StackFrame::new_vector_shared_ptr_StackFrame_ref(&raw mut frames);
            Self::ctor(
                p_2,
                t_3.live(),
                maxAsyncDepth,
                shared_ptr_AsyncStackTrace::__Cr_new_shared_ptr_AsyncStackTrace_ref_93f5e(asyncParent),
                &raw const externalParent,
            );
            unique_ptr_V8StackTraceImpl::new_8653(p_2)
        }
    }

    // static
    pub unsafe fn capture(debugger: *mut V8Debugger, maxStackSize: i32) -> unique_ptr_V8StackTraceImpl {
        let isolate = V8Debugger::isolate(debugger);
        let _handleScope = rt::scoped(HandleScope::new(isolate));
        let mut v8StackTrace = Local_StackTrace::new();
        if Isolate::InContext(isolate) {
            v8StackTrace = StackTrace::CurrentStackTrace(isolate, maxStackSize, stackTraceOptions);
        }
        Self::create(debugger, v8StackTrace, maxStackSize)
    }

    pub unsafe fn ctor(
        this: *mut Self,
        frames: *mut vector_shared_ptr_StackFrame,
        maxAsyncDepth: i32,
        mut asyncParent: shared_ptr_AsyncStackTrace,
        externalParent: *const V8StackTraceId,
    ) {
        let _asyncParent = rt::guard(&raw mut asyncParent);
        *(this as *mut V8StackTrace) = V8StackTrace::new();
        (*this).base.vptr = &raw const V8StackTraceImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_frames = vector_shared_ptr_StackFrame::new_vector_shared_ptr_StackFrame_ref(frames);
        (*this).m_maxAsyncDepth = maxAsyncDepth;
        (*this).m_asyncParent = weak_ptr_AsyncStackTrace::new_AsyncStackTrace_0(asyncParent);
        (*this).m_externalParent = *externalParent;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8StackTraceImpl_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr_AsyncStackTrace::dtor(&raw mut (*this).m_asyncParent);
        vector_shared_ptr_StackFrame::dtor(&raw mut (*this).m_frames);
        V8StackTrace::dtor(this as *mut V8StackTrace);
    }

    pub unsafe fn clone(this: *mut Self) -> unique_ptr_V8StackTrace {
        let mut t_3 = rt::room!(V8StackTraceId);
        rt::temp!(t_2, vector_shared_ptr_StackFrame);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        vector_shared_ptr_StackFrame::ctor_vector_shared_ptr_StackFrame_ref(t_2.p(), &raw const (*this).m_frames);
        Self::ctor(p_1, t_2.live(), 0, shared_ptr_AsyncStackTrace::new(), {
            V8StackTraceId::ctor(&raw mut t_3);
            &raw mut t_3
        });
        unique_ptr_V8StackTrace::new_default_delete_V8StackTrace_0_V8StackTrace_ptr(p_1 as *mut V8StackTrace)
    }

    pub unsafe fn firstNonEmptySourceURL(this: *const Self) -> StringView {
        let mut current = rt::room!(V8StackTraceImpl_StackFrameIterator);
        V8StackTraceImpl_StackFrameIterator::ctor(&raw mut current, this);
        while !V8StackTraceImpl_StackFrameIterator::done(&raw mut current) {
            if String16::length(StackFrame::sourceURL(V8StackTraceImpl_StackFrameIterator::frame(&raw mut current)))
                != 0
            {
                return toStringView(StackFrame::sourceURL(V8StackTraceImpl_StackFrameIterator::frame(
                    &raw mut current,
                )));
            }
            V8StackTraceImpl_StackFrameIterator::next(&raw mut current);
        }
        StringView::new()
    }

    pub unsafe fn isEmpty(this: *const Self) -> bool {
        vector_shared_ptr_StackFrame::empty(&raw const (*this).m_frames)
    }

    pub unsafe fn topSourceURL(this: *const Self) -> StringView {
        toStringView(StackFrame::sourceURL(
            (*vector_shared_ptr_StackFrame::op_index_const(&raw const (*this).m_frames, 0)).op_arrow(),
        ))
    }

    pub unsafe fn topLineNumber(this: *const Self) -> i32 {
        StackFrame::lineNumber(
            (*vector_shared_ptr_StackFrame::op_index_const(&raw const (*this).m_frames, 0)).op_arrow(),
        )
        .wrapping_add(1)
    }

    pub unsafe fn topColumnNumber(this: *const Self) -> i32 {
        StackFrame::columnNumber(
            (*vector_shared_ptr_StackFrame::op_index_const(&raw const (*this).m_frames, 0)).op_arrow(),
        )
        .wrapping_add(1)
    }

    pub unsafe fn topScriptId(this: *const Self) -> i32 {
        StackFrame::scriptId((*vector_shared_ptr_StackFrame::op_index_const(&raw const (*this).m_frames, 0)).op_arrow())
    }

    pub unsafe fn topFunctionName(this: *const Self) -> StringView {
        toStringView(StackFrame::functionName(
            (*vector_shared_ptr_StackFrame::op_index_const(&raw const (*this).m_frames, 0)).op_arrow(),
        ))
    }

    pub unsafe fn isTopScriptOpaque(this: *const Self) -> bool {
        StackFrame::isScriptOpaque(
            (*vector_shared_ptr_StackFrame::op_index_const(&raw const (*this).m_frames, 0)).op_arrow(),
        )
    }

    pub unsafe fn frames(ret: *mut vector_V8StackFrame, this: *const Self) {
        *ret = vector_V8StackFrame::new();
        let _ret = rt::guard(ret);
        vector_V8StackFrame::reserve(ret, vector_shared_ptr_StackFrame::size(&raw const (*this).m_frames));
        for frame in rt::each(
            vector_shared_ptr_StackFrame::begin_const(&raw const (*this).m_frames).__i_,
            vector_shared_ptr_StackFrame::end(&raw const (*this).m_frames).__i_,
        ) {
            if (*frame).to_bool() {
                vector_V8StackFrame::emplace_back_V8StackFrame(
                    ret,
                    &mut V8StackFrame {
                        sourceURL: toStringView(StackFrame::sourceURL((*frame).op_arrow())),
                        functionName: toStringView(StackFrame::functionName((*frame).op_arrow())),
                        lineNumber: StackFrame::lineNumber((*frame).op_arrow()).wrapping_add(1),
                        columnNumber: StackFrame::columnNumber((*frame).op_arrow()).wrapping_add(1),
                        scriptId: StackFrame::scriptId((*frame).op_arrow()),
                    },
                );
            }
        }
        _ret.forget();
    }

    pub unsafe fn buildInspectorObjectImpl(
        this: *const Self,
        debugger: *mut V8Debugger,
    ) -> __Cr_unique_ptr_StackTrace_d8333 {
        Self::buildInspectorObjectImpl_i32(this, debugger, (*this).m_maxAsyncDepth)
    }

    pub unsafe fn buildInspectorObjectImpl_i32(
        this: *const Self,
        debugger: *mut V8Debugger,
        maxAsyncDepth: i32,
    ) -> __Cr_unique_ptr_StackTrace_d8333 {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, shared_ptr_AsyncStackTrace);
        String16::ctor(t_1.p());
        buildInspectorObjectCommon(
            debugger,
            &raw const (*this).m_frames,
            t_1.live(),
            {
                *t_2.p() = weak_ptr_AsyncStackTrace::lock(&raw const (*this).m_asyncParent);
                t_2.live()
            },
            &raw const (*this).m_externalParent,
            maxAsyncDepth,
        )
    }

    pub unsafe fn buildInspectorObject(this: *const Self, maxAsyncDepth: i32) -> __Cr_unique_ptr_StackTrace_df7a0 {
        __Cr_unique_ptr_StackTrace_df7a0::new_StackTrace_e347(
            &mut rt::scoped(Self::buildInspectorObjectImpl_i32(
                this,
                std::ptr::null_mut::<V8Debugger>(),
                maxAsyncDepth.min((*this).m_maxAsyncDepth),
            ))
            .0,
        )
    }

    pub unsafe fn toString(this: *const Self) -> unique_ptr_StringBuffer {
        let mut stackTrace = rt::room!(String16Builder);
        String16Builder::ctor(&raw mut stackTrace);
        let _stackTrace = rt::guard(&raw mut stackTrace);
        let mut i: usize = 0;
        while i < vector_shared_ptr_StackFrame::size(&raw const (*this).m_frames) {
            let frame: *const StackFrame =
                (*vector_shared_ptr_StackFrame::op_index_const(&raw const (*this).m_frames, i)).op_deref();
            {
                rt::temp!(t_2, String16);
                rt::temp!(t_1, String16);
                op_add(t_1.p(), c"\n    at ".as_ptr(), {
                    if String16::length(StackFrame::functionName(frame)) != 0 {
                        String16::v8_inspector_ctor_String16_ref_58ce5(t_2.p(), StackFrame::functionName(frame));
                    } else {
                        String16::ctor_i8_ptr(t_2.p(), c"(anonymous function)".as_ptr());
                    }
                    t_2.live()
                });
                String16Builder::append_String16_ref(&raw mut stackTrace, t_1.live());
            }
            {
                rt::temp!(t_3, String16);
                String16::ctor_i8_ptr(t_3.p(), c" (".as_ptr());
                String16Builder::append_String16_ref(&raw mut stackTrace, t_3.live());
            }
            String16Builder::append_String16_ref(&raw mut stackTrace, StackFrame::sourceURL(frame));
            String16Builder::append(&raw mut stackTrace, b':' as i8);
            {
                rt::temp!(t_4, String16);
                String16::fromInteger(t_4.p(), StackFrame::lineNumber(frame).wrapping_add(1));
                String16Builder::append_String16_ref(&raw mut stackTrace, t_4.live());
            }
            String16Builder::append(&raw mut stackTrace, b':' as i8);
            {
                rt::temp!(t_5, String16);
                String16::fromInteger(t_5.p(), StackFrame::columnNumber(frame).wrapping_add(1));
                String16Builder::append_String16_ref(&raw mut stackTrace, t_5.live());
            }
            String16Builder::append(&raw mut stackTrace, b')' as i8);
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_6, String16);
            String16Builder::toString(t_6.p(), &raw mut stackTrace);
            StringBufferFrom(t_6.live())
        }
    }

    pub unsafe fn isEqualIgnoringTopFrame(this: *const Self, stackTrace: *mut Self) -> bool {
        let mut current = rt::room!(V8StackTraceImpl_StackFrameIterator);
        V8StackTraceImpl_StackFrameIterator::ctor(&raw mut current, this);
        let mut target = rt::room!(V8StackTraceImpl_StackFrameIterator);
        V8StackTraceImpl_StackFrameIterator::ctor(&raw mut target, stackTrace);
        V8StackTraceImpl_StackFrameIterator::next(&raw mut current);
        V8StackTraceImpl_StackFrameIterator::next(&raw mut target);
        while !V8StackTraceImpl_StackFrameIterator::done(&raw mut current)
            && !V8StackTraceImpl_StackFrameIterator::done(&raw mut target)
        {
            if !StackFrame::isEqual(
                V8StackTraceImpl_StackFrameIterator::frame(&raw mut current),
                V8StackTraceImpl_StackFrameIterator::frame(&raw mut target),
            ) {
                return false;
            }
            V8StackTraceImpl_StackFrameIterator::next(&raw mut current);
            V8StackTraceImpl_StackFrameIterator::next(&raw mut target);
        }
        V8StackTraceImpl_StackFrameIterator::done(&raw mut current)
            == V8StackTraceImpl_StackFrameIterator::done(&raw mut target)
    }
}

impl V8StackTraceImpl_StackFrameIterator {
    pub unsafe fn ctor(this: *mut Self, stackTrace: *const V8StackTraceImpl) {
        (*this).m_currentIt = vector_shared_ptr_StackFrame::begin_const(&raw const (*stackTrace).m_frames);
        (*this).m_currentEnd = vector_shared_ptr_StackFrame::end(&raw const (*stackTrace).m_frames);
        (*this).m_parent =
            { rt::scoped(weak_ptr_AsyncStackTrace::lock(&raw const (*stackTrace).m_asyncParent)).0.get() };
    }

    pub unsafe fn next(this: *mut Self) {
        if op_eq___wrap_iter_const_shared_ptr_StackFrame_ptr_ref((*this).m_currentIt, (*this).m_currentEnd) {
            return;
        }
        __wrap_iter_const_shared_ptr_StackFrame_ptr::op_inc(&raw mut (*this).m_currentIt);
        while op_eq___wrap_iter_const_shared_ptr_StackFrame_ptr_ref((*this).m_currentIt, (*this).m_currentEnd)
            && !(*this).m_parent.is_null()
        {
            let frames: *const vector_shared_ptr_StackFrame = AsyncStackTrace::frames((*this).m_parent);
            (*this).m_currentIt = vector_shared_ptr_StackFrame::begin_const(frames);
            (*this).m_currentEnd = vector_shared_ptr_StackFrame::end(frames);
            (*this).m_parent =
                rt::scoped(weak_ptr_AsyncStackTrace::lock(&rt::scoped(AsyncStackTrace::parent((*this).m_parent)).0))
                    .0
                    .get();
        }
    }

    pub unsafe fn done(this: *mut Self) -> bool {
        op_eq___wrap_iter_const_shared_ptr_StackFrame_ptr_ref((*this).m_currentIt, (*this).m_currentEnd)
    }

    pub unsafe fn frame(this: *mut Self) -> *mut StackFrame { (*(*this).m_currentIt.op_arrow()).get() }
}

impl AsyncStackTrace {
    // static
    pub unsafe fn capture(
        debugger: *mut V8Debugger,
        description: *const String16,
        skipFrameCount: i32,
    ) -> shared_ptr_AsyncStackTrace {
        let maxStackSize = V8Debugger::maxCallStackSizeToCapture(debugger);
        let isolate = V8Debugger::isolate(debugger);
        let _handleScope = rt::scoped(HandleScope::new(isolate));
        let mut frames = vector_shared_ptr_StackFrame::new();
        let _frames = rt::guard(&raw mut frames);
        let mut asyncParent = shared_ptr_AsyncStackTrace::new();
        let _asyncParent = rt::guard(&raw mut asyncParent);
        let mut externalParent = rt::room!(V8StackTraceId);
        V8StackTraceId::ctor(&raw mut externalParent);
        if Isolate::InContext(isolate) {
            let v8StackTrace = StackTrace::CurrentStackTrace(isolate, maxStackSize, stackTraceOptions);
            {
                rt::temp!(t_1, vector_shared_ptr_StackFrame);
                toFramesVector(t_1.p(), debugger, v8StackTrace, maxStackSize);
                vector_shared_ptr_StackFrame::op_assign(&raw mut frames, t_1.live())
            };
            if skipFrameCount > 0 && !vector_shared_ptr_StackFrame::empty(&raw const frames) {
                let to_skip: i32 = skipFrameCount.min(vector_shared_ptr_StackFrame::size(&raw const frames) as i32);
                vector_shared_ptr_StackFrame::erase(
                    &raw mut frames,
                    __wrap_iter_const_shared_ptr_StackFrame_ptr::new_shared_ptr_StackFrame_ptr_0(
                        vector_shared_ptr_StackFrame::begin(&raw mut frames),
                    ),
                    __wrap_iter_const_shared_ptr_StackFrame_ptr::new_shared_ptr_StackFrame_ptr_0(
                        vector_shared_ptr_StackFrame::begin(&raw mut frames).op_add(to_skip as isize),
                    ),
                );
            }
            V8Debugger::asyncParentFor(
                debugger,
                StackTrace::GetID(Local_StackTrace::op_arrow(&raw const v8StackTrace)),
                &raw mut asyncParent,
                &raw mut externalParent,
            );
        }
        if vector_shared_ptr_StackFrame::empty(&raw const frames)
            && !asyncParent.to_bool()
            && V8StackTraceId::IsInvalid(&raw const externalParent)
        {
            return shared_ptr_AsyncStackTrace::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if asyncParent.to_bool()
            && vector_shared_ptr_StackFrame::empty(&raw const frames)
            && (String16::op_eq(&raw const (*asyncParent.op_arrow()).m_description, description)
                || String16::isEmpty(description))
        {
            return shared_ptr_AsyncStackTrace::__Cr_new_shared_ptr_AsyncStackTrace_ref_f7b48(&raw mut asyncParent);
        }
        {
            rt::temp!(t_3, vector_shared_ptr_StackFrame);
            let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
            *t_3.p() = vector_shared_ptr_StackFrame::new_vector_shared_ptr_StackFrame_ref(&raw mut frames);
            Self::ctor(
                p_2,
                description,
                t_3.live(),
                shared_ptr_AsyncStackTrace::__Cr_new_shared_ptr_AsyncStackTrace_ref_93f5e(asyncParent),
                &raw const externalParent,
            );
            shared_ptr_AsyncStackTrace::new_AsyncStackTrace_0(p_2)
        }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        description: *const String16,
        frames: *mut vector_shared_ptr_StackFrame,
        mut asyncParent: shared_ptr_AsyncStackTrace,
        externalParent: *const V8StackTraceId,
    ) {
        let _asyncParent = rt::guard(&raw mut asyncParent);
        (*this).m_id = 0;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_description, description);
        (*this).m_frames = vector_shared_ptr_StackFrame::new_vector_shared_ptr_StackFrame_ref(frames);
        (*this).m_asyncParent = weak_ptr_AsyncStackTrace::new_AsyncStackTrace_0(asyncParent);
        (*this).m_externalParent = *externalParent;
    }

    pub unsafe fn buildInspectorObject(
        this: *const Self,
        debugger: *mut V8Debugger,
        maxAsyncDepth: i32,
    ) -> __Cr_unique_ptr_StackTrace_d8333 {
        buildInspectorObjectCommon(
            debugger,
            &raw const (*this).m_frames,
            &raw const (*this).m_description,
            &rt::scoped(weak_ptr_AsyncStackTrace::lock(&raw const (*this).m_asyncParent)).0,
            &raw const (*this).m_externalParent,
            maxAsyncDepth,
        )
    }

    pub unsafe fn store(debugger: *mut V8Debugger, mut stack: shared_ptr_AsyncStackTrace) -> usize {
        let _stack = rt::guard(&raw mut stack);
        if (*stack.op_arrow()).m_id != 0 {
            return (*stack.op_arrow()).m_id;
        }
        (*stack.op_arrow()).m_id = V8Debugger::storeStackTrace(
            debugger,
            shared_ptr_AsyncStackTrace::__Cr_new_shared_ptr_AsyncStackTrace_ref_93f5e(stack),
        );
        (*stack.op_arrow()).m_id
    }

    pub unsafe fn description(this: *const Self) -> *const String16 { &raw const (*this).m_description }

    pub unsafe fn parent(this: *const Self) -> weak_ptr_AsyncStackTrace {
        weak_ptr_AsyncStackTrace::new_weak_ptr_AsyncStackTrace_ref((*this).m_asyncParent)
    }

    pub unsafe fn isEmpty(this: *const Self) -> bool {
        vector_shared_ptr_StackFrame::empty(&raw const (*this).m_frames)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrame {
    pub m_functionName: String16,
    pub m_scriptId: i32,
    pub m_sourceURL: String16,
    pub m_lineNumber: i32,
    pub m_columnNumber: i32,
    pub m_hasSourceURLComment: bool,
    pub m_isScriptOpaque: bool,
}

impl StackFrame {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).m_sourceURL);
        String16::dtor(&raw mut (*this).m_functionName);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImpl {
    pub base: V8StackTrace,
    pub m_frames: vector_shared_ptr_StackFrame,
    pub m_maxAsyncDepth: i32,
    pub m_asyncParent: weak_ptr_AsyncStackTrace,
    pub m_externalParent: V8StackTraceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImpl_vtable {
    pub firstNonEmptySourceURL: unsafe fn(*const V8StackTraceImpl) -> StringView,
    pub isEmpty: unsafe fn(*const V8StackTraceImpl) -> bool,
    pub topSourceURL: unsafe fn(*const V8StackTraceImpl) -> StringView,
    pub topLineNumber: unsafe fn(*const V8StackTraceImpl) -> i32,
    pub topColumnNumber: unsafe fn(*const V8StackTraceImpl) -> i32,
    pub topScriptId: unsafe fn(*const V8StackTraceImpl) -> i32,
    pub topFunctionName: unsafe fn(*const V8StackTraceImpl) -> StringView,
    pub isTopScriptOpaque: unsafe fn(*const V8StackTraceImpl) -> bool,
    pub destroy: unsafe fn(*mut V8StackTraceImpl),
    pub delete: unsafe fn(*mut V8StackTraceImpl),
    pub buildInspectorObject: unsafe fn(*const V8StackTraceImpl, i32) -> __Cr_unique_ptr_StackTrace_df7a0,
    pub toString: unsafe fn(*const V8StackTraceImpl) -> unique_ptr_StringBuffer,
    pub clone: unsafe fn(*mut V8StackTraceImpl) -> unique_ptr_V8StackTrace,
    pub frames: unsafe fn(*mut vector_V8StackFrame, *const V8StackTraceImpl),
}

pub static V8StackTraceImpl_VTABLE: rt::Const<(rt::VTable<V8StackTraceImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8StackTraceImpl_vtable {
        firstNonEmptySourceURL: V8StackTraceImpl::firstNonEmptySourceURL,
        isEmpty: V8StackTraceImpl::isEmpty,
        topSourceURL: V8StackTraceImpl::topSourceURL,
        topLineNumber: V8StackTraceImpl::topLineNumber,
        topColumnNumber: V8StackTraceImpl::topColumnNumber,
        topScriptId: V8StackTraceImpl::topScriptId,
        topFunctionName: V8StackTraceImpl::topFunctionName,
        isTopScriptOpaque: V8StackTraceImpl::isTopScriptOpaque,
        destroy: V8StackTraceImpl::dtor,
        delete: |p0| unsafe {
            V8StackTraceImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildInspectorObject: V8StackTraceImpl::buildInspectorObject,
        toString: V8StackTraceImpl::toString,
        clone: V8StackTraceImpl::clone,
        frames: V8StackTraceImpl::frames,
    },
},));

impl V8StackTraceImpl {
    pub const kDefaultMaxCallStackSizeToCapture: i32 = 200;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceImpl_StackFrameIterator {
    pub m_currentIt: __wrap_iter_const_shared_ptr_StackFrame_ptr,
    pub m_currentEnd: __wrap_iter_const_shared_ptr_StackFrame_ptr,
    pub m_parent: *mut AsyncStackTrace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncStackTrace {
    pub m_id: usize,
    pub m_description: String16,
    pub m_frames: vector_shared_ptr_StackFrame,
    pub m_asyncParent: weak_ptr_AsyncStackTrace,
    pub m_externalParent: V8StackTraceId,
}

impl AsyncStackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        weak_ptr_AsyncStackTrace::dtor(&raw mut (*this).m_asyncParent);
        vector_shared_ptr_StackFrame::dtor(&raw mut (*this).m_frames);
        String16::dtor(&raw mut (*this).m_description);
    }

    #[inline]
    pub unsafe fn frames(this: *const Self) -> *const vector_shared_ptr_StackFrame { &raw const (*this).m_frames }
}
