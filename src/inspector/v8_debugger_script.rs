// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
//
// Copyright (C) 2008 Apple Inc. All rights reserved.
// Copyright (C) 2010 Google Inc. All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions
// are met:
//
// 1.  Redistributions of source code must retain the above copyright
//     notice, this list of conditions and the following disclaimer.
// 2.  Redistributions in binary form must reproduce the above copyright
//     notice, this list of conditions and the following disclaimer in the
//     documentation and/or other materials provided with the distribution.
// 3.  Neither the name of Apple Computer, Inc. ("Apple") nor the names of
//     its contributors may be used to endorse or promote products derived
//     from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY APPLE AND ITS CONTRIBUTORS "AS IS" AND ANY
// EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
// WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
// DISCLAIMED. IN NO EVENT SHALL APPLE OR ITS CONTRIBUTORS BE LIABLE FOR ANY
// DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
// (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
// LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
// ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
// THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From src/inspector/v8-debugger-script.cc, src/inspector/v8-debugger-script.h

use crate::include::v8_inspector::{StringBuffer, StringBuffer_vtable, V8InspectorClient, V8InspectorClient_vtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_ScriptSource, Local_String_, MaybeLocal_String_, v8_Local_Script_dacc5,
};
use crate::include::v8_maybe::{Maybe_i32, Maybe_span_const_u8, Maybe_vector_u8};
use crate::include::v8_persistent_handle::{
    Global_ScriptSource, PersistentBase_ScriptSource, v8_Global_Script_12db9, v8_PersistentBase_Script_92194,
};
use crate::include::v8_primitive::{String_, String__WriteFlags};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_V8DebuggerScript, weak_callback_type};
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_u16_array_f4b3c, unique_ptr_StringBuffer};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_BreakLocation_10815, vector_DebugSymbols, vector_i32};
use crate::src::debug::debug_interface::{
    DisassemblyCollector, ResetBlackboxedStateCache, Script, ScriptSource, WasmScript, script_get_source_offset_mode,
};
use crate::src::debug::interface_types::{Location, kCommonBreakLocation};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{toProtocolString, toString16, toStringView, toV8String};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::utils::sha_256::{SHA256_hash, kSizeOfSha256Digest};

pub static kGlobalDebuggerScriptHandleLabel: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"DevTools debugger"));

pub unsafe fn calculateHash(ret: *mut String16, isolate: *mut Isolate, source: Local_String_) {
    let length = String_::Length(Local_String_::op_arrow(&raw const source)) as u32;
    let mut buffer = __Cr_unique_ptr_u16_array_f4b3c::new_u16_ptr_5aff(rt::operator_new(rt::array_size::<u16>(
        length as usize,
        0,
    )) as *mut u16);
    let _buffer = rt::guard(&raw mut buffer);
    String_::Write(
        Local_String_::op_arrow(&raw const source),
        isolate,
        0,
        length,
        buffer.get(),
        String__WriteFlags::kNone as i32,
    );
    let sizeInBytes: usize = size_of::<u16>().wrapping_mul(length as usize);
    let data: *const u8 = buffer.get() as *const u8;
    rt::large!(hash, [u8; 32]);
    SHA256_hash(data as *const rt::c_void, sizeInBytes, hash as *mut u8);
    let mut formatted_hash = rt::room!(String16Builder);
    String16Builder::ctor(&raw mut formatted_hash);
    let _formatted_hash = rt::guard(&raw mut formatted_hash);
    for i in 0..kSizeOfSha256Digest {
        String16Builder::appendUnsignedAsHex(&raw mut formatted_hash, *(hash as *mut u8).add(i));
    }
    String16Builder::toString(ret, &raw mut formatted_hash);
}

impl V8DebuggerScript {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        script: v8_Local_Script_dacc5,
        hadCompileError: bool,
        executionContextId: i32,
        agent: *mut V8DebuggerAgentImpl,
        client: *mut V8InspectorClient,
    ) {
        String16::fromInteger(&raw mut (*this).m_id, Script::Id(v8_Local_Script_dacc5::op_arrow(&raw const script)));
        Self::GetScriptURL(&raw mut (*this).m_url, isolate, script, client);
        (*this).m_hasSourceURLComment = false;
        (*this).m_executionContextId = executionContextId;
        (*this).m_isolate = isolate;
        Self::GetScriptName(&raw mut (*this).m_embedderName, isolate, script, client);
        (*this).m_agent = agent;
        String16::ctor(&raw mut (*this).m_sourceMappingURL);
        String16::ctor(&raw mut (*this).m_buildId);
        (*this).m_hadCompileError = hadCompileError;
        (*this).m_isModule = false;
        String16::ctor(&raw mut (*this).m_hash);
        (*this).m_startLine = 0;
        (*this).m_startColumn = 0;
        (*this).m_endLine = 0;
        (*this).m_endColumn = 0;
        (*this).m_script = v8_Global_Script_12db9::new();
        (*this).m_scriptSource = Global_ScriptSource::new();
        Self::Initialize(this, script);
    }

    pub unsafe fn source(ret: *mut String16, this: *const Self, pos: usize, len: usize) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut v8Source = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &ScriptSource::JavaScriptCode(Local_ScriptSource::op_arrow(&PersistentBase_ScriptSource::Get(
                &raw const (*this).m_scriptSource.base,
                (*this).m_isolate,
            ))),
            &raw mut v8Source,
        ) {
            String16::ctor(ret);
            return;
        }
        if pos >= String_::Length(Local_String_::op_arrow(&raw const v8Source)) as usize {
            String16::ctor(ret);
            return;
        }
        let substringLength: usize =
            len.min((String_::Length(Local_String_::op_arrow(&raw const v8Source)) as usize).wrapping_sub(pos));
        let mut buffer = __Cr_unique_ptr_u16_array_f4b3c::new_u16_ptr_5aff(rt::operator_new(rt::array_size::<u16>(
            substringLength,
            0,
        )) as *mut u16);
        let _buffer = rt::guard(&raw mut buffer);
        String_::Write(
            Local_String_::op_arrow(&raw const v8Source),
            (*this).m_isolate,
            pos as u32,
            substringLength as u32,
            buffer.get(),
            String__WriteFlags::kNone as i32,
        );
        String16::v8_inspector_ctor_u16_ptr_usize_d7b1a(ret, buffer.get(), substringLength);
    }

    pub unsafe fn getWasmBytecode(ret: *mut Maybe_vector_u8, this: *const Self, max_size: usize) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        ScriptSource::GetWasmBytecode(
            ret,
            Local_ScriptSource::op_arrow(&PersistentBase_ScriptSource::Get(
                &raw const (*this).m_scriptSource.base,
                (*this).m_isolate,
            )),
            max_size,
        );
    }

    pub unsafe fn getDebugSymbols(ret: *mut vector_DebugSymbols, this: *const Self) {
        let script = Self::script(this);
        if !Script::IsWasm(v8_Local_Script_dacc5::op_arrow(&raw const script)) {
            *ret = vector_DebugSymbols::new();
            return;
        }
        WasmScript::GetDebugSymbols(ret, WasmScript::Cast(v8_Local_Script_dacc5::op_deref(&raw const script)));
    }

    pub unsafe fn Disassemble(
        this: *const Self,
        collector: *mut DisassemblyCollector,
        function_body_offsets: *mut vector_i32,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let script = Self::script(this);
        WasmScript::Disassemble(
            WasmScript::Cast(v8_Local_Script_dacc5::op_deref(&raw const script)),
            collector,
            function_body_offsets,
        );
    }

    pub unsafe fn codeOffset(this: *const Self) -> i32 {
        if Script::IsWasm(v8_Local_Script_dacc5::op_arrow(&Self::script(this))) {
            return WasmScript::CodeOffset(WasmScript::Cast(v8_Local_Script_dacc5::op_deref(&Self::script(this))));
        }
        0
    }

    pub unsafe fn length(this: *const Self) -> i32 {
        ScriptSource::Length(Local_ScriptSource::op_arrow(&PersistentBase_ScriptSource::Get(
            &raw const (*this).m_scriptSource.base,
            (*this).m_isolate,
        ))) as i32
    }

    pub unsafe fn setSourceMappingURL(this: *mut Self, sourceMappingURL: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_sourceMappingURL, sourceMappingURL);
    }

    pub unsafe fn getPossibleBreakpoints(
        this: *mut Self,
        start: *const Location,
        end: *const Location,
        restrictToFunction: bool,
        locations: *mut __Cr_vector_BreakLocation_10815,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let script = v8_PersistentBase_Script_92194::Get(&raw const (*this).m_script.base, (*this).m_isolate);
        let mut allLocations = __Cr_vector_BreakLocation_10815::new();
        let _allLocations = rt::guard(&raw mut allLocations);
        if !Script::GetPossibleBreakpoints(
            v8_Local_Script_dacc5::op_arrow(&raw const script),
            start,
            end,
            restrictToFunction,
            &raw mut allLocations,
        ) {
            return false;
        }
        if __Cr_vector_BreakLocation_10815::empty(&raw const allLocations) {
            return true;
        }
        let mut current = *__Cr_vector_BreakLocation_10815::op_index(&raw mut allLocations, 0);
        let mut i: usize = 1;
        while i < __Cr_vector_BreakLocation_10815::size(&raw const allLocations) {
            if Location::GetLineNumber(
                __Cr_vector_BreakLocation_10815::op_index(&raw mut allLocations, i) as *const Location
            ) == Location::GetLineNumber(&raw const current.base)
                && Location::GetColumnNumber(
                    __Cr_vector_BreakLocation_10815::op_index(&raw mut allLocations, i) as *const Location
                ) == Location::GetColumnNumber(&raw const current.base)
            {
                if (*__Cr_vector_BreakLocation_10815::op_index(&raw mut allLocations, i)).type_() as i32
                    != kCommonBreakLocation as i32
                {
                    // debugger can returns more then one break location at the same
                    // source location, e.g. foo() - in this case there are two break
                    // locations before foo: for statement and for function call, we can
                    // merge them for inspector and report only one with call type.
                    current = *__Cr_vector_BreakLocation_10815::op_index(&raw mut allLocations, i);
                }
            } else {
                __Cr_vector_BreakLocation_10815::push_back(locations, &raw const current);
                current = *__Cr_vector_BreakLocation_10815::op_index(&raw mut allLocations, i);
            }
            i = i.wrapping_add(1);
        }
        __Cr_vector_BreakLocation_10815::push_back(locations, &raw const current);
        true
    }

    pub unsafe fn resetBlackboxedStateCache(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        ResetBlackboxedStateCache(
            (*this).m_isolate,
            v8_PersistentBase_Script_92194::Get(&raw const (*this).m_script.base, (*this).m_isolate),
        );
    }

    pub unsafe fn offset(this: *const Self, lineNumber: i32, columnNumber: i32) -> Maybe_i32 {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        {
            let mut t_1 = rt::room!(Location);
            Script::GetSourceOffset(
                v8_Local_Script_dacc5::op_arrow(&v8_PersistentBase_Script_92194::Get(
                    &raw const (*this).m_script.base,
                    (*this).m_isolate,
                )),
                {
                    Location::ctor_i32(&raw mut t_1, lineNumber, columnNumber);
                    &raw mut t_1
                },
                script_get_source_offset_mode::kStrict,
            )
        }
    }

    pub unsafe fn location(this: *const Self, offset: i32) -> Location {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::GetSourceLocation(
            v8_Local_Script_dacc5::op_arrow(&v8_PersistentBase_Script_92194::Get(
                &raw const (*this).m_script.base,
                (*this).m_isolate,
            )),
            offset,
        )
    }

    pub unsafe fn setBreakpoint(
        this: *const Self,
        condition: *const String16,
        location: *mut Location,
        id: *mut i32,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::SetBreakpoint(
            v8_Local_Script_dacc5::op_arrow(&Self::script(this)),
            toV8String((*this).m_isolate, condition),
            location,
            id,
        )
    }

    pub unsafe fn setInstrumentationBreakpoint(this: *const Self, id: *mut i32) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::SetInstrumentationBreakpoint(v8_Local_Script_dacc5::op_arrow(&Self::script(this)), id)
    }

    pub unsafe fn hash(this: *const Self) -> *const String16 {
        if !String16::isEmpty(&raw const (*(this as *mut Self)).m_hash) {
            return &raw const (*(this as *mut Self)).m_hash;
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut v8Source = Local_String_::new();
        if !MaybeLocal_String_::ToLocal_String_(
            &ScriptSource::JavaScriptCode(Local_ScriptSource::op_arrow(&PersistentBase_ScriptSource::Get(
                &raw const (*this).m_scriptSource.base,
                (*this).m_isolate,
            ))),
            &raw mut v8Source,
        ) {
            v8Source = String_::Empty((*this).m_isolate);
        }
        {
            rt::temp!(t_1, String16);
            calculateHash(t_1.p(), (*this).m_isolate, v8Source);
            String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*(this as *mut Self)).m_hash, t_1.live())
        };
        &raw const (*(this as *mut Self)).m_hash
    }

    pub unsafe fn buildId(ret: *mut String16, this: *const Self) {
        if !String16::isEmpty(&raw const (*(this as *mut Self)).m_buildId) {
            String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*(this as *mut Self)).m_buildId);
            return;
        }
        let script = Self::script(this);
        if (*this).m_language == v8_debugger_script_language::WebAssembly {
            let maybe_build_id =
                WasmScript::GetModuleBuildId(WasmScript::Cast(v8_Local_Script_dacc5::op_deref(&raw const script)));
            if Maybe_span_const_u8::IsJust(&raw const maybe_build_id) {
                let buildId = Maybe_span_const_u8::FromJust(&raw const maybe_build_id);
                let mut buildIdFormatter = rt::room!(String16Builder);
                String16Builder::ctor(&raw mut buildIdFormatter);
                let _buildIdFormatter = rt::guard(&raw mut buildIdFormatter);
                for i in 0..buildId.size() {
                    String16Builder::appendUnsignedAsHex(&raw mut buildIdFormatter, *buildId.op_index(i));
                }
                {
                    rt::temp!(t_1, String16);
                    String16Builder::toString(t_1.p(), &raw mut buildIdFormatter);
                    String16::v8_inspector_op_assign_String16_ref_3cee2(
                        &raw mut (*(this as *mut Self)).m_buildId,
                        t_1.live(),
                    )
                };
            }
        }
        if (*this).m_language == v8_debugger_script_language::JavaScript {
            let mut debugId = Local_String_::new();
            if MaybeLocal_String_::ToLocal_String_(
                &Script::DebugId(v8_Local_Script_dacc5::op_arrow(&raw const script)),
                &raw mut debugId,
            ) {
                {
                    rt::temp!(t_2, String16);
                    toProtocolString(t_2.p(), (*this).m_isolate, debugId);
                    String16::v8_inspector_op_assign_String16_ref_3cee2(
                        &raw mut (*(this as *mut Self)).m_buildId,
                        t_2.live(),
                    )
                };
            }
        }
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*(this as *mut Self)).m_buildId);
    }

    pub unsafe fn setBuildId(this: *mut Self, buildId: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_buildId, buildId);
    }

    // static
    pub unsafe fn GetScriptURL(
        ret: *mut String16,
        isolate: *mut Isolate,
        script: v8_Local_Script_dacc5,
        client: *mut V8InspectorClient,
    ) {
        let mut sourceURL = Local_String_::new();
        if MaybeLocal_String_::ToLocal_String_(
            &Script::SourceURL(v8_Local_Script_dacc5::op_arrow(&raw const script)),
            &raw mut sourceURL,
        ) && String_::Length(Local_String_::op_arrow(&raw const sourceURL)) > 0
        {
            toProtocolString(ret, isolate, sourceURL);
            return;
        }
        Self::GetScriptName(ret, isolate, script, client);
    }

    // static
    pub unsafe fn GetScriptName(
        ret: *mut String16,
        isolate: *mut Isolate,
        script: v8_Local_Script_dacc5,
        client: *mut V8InspectorClient,
    ) {
        let mut v8Name = Local_String_::new();
        if MaybeLocal_String_::ToLocal_String_(
            &Script::Name(v8_Local_Script_dacc5::op_arrow(&raw const script)),
            &raw mut v8Name,
        ) && String_::Length(Local_String_::op_arrow(&raw const v8Name)) > 0
        {
            let mut name = rt::room!(String16);
            toProtocolString(&raw mut name, isolate, v8Name);
            let _name = rt::guard(&raw mut name);
            let mut url: unique_ptr_StringBuffer = ((**(client as *const *const V8InspectorClient_vtable))
                .resourceNameToUrl)(
                client, &toStringView(&raw const name)
            );
            let _url = rt::guard(&raw mut url);
            if url.to_bool() {
                let this_1 = url.op_arrow() as *const StringBuffer;
                toString16(ret, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
            } else {
                String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const name);
            }
            return;
        }
        String16::ctor(ret);
    }

    pub unsafe fn script(this: *const Self) -> v8_Local_Script_dacc5 {
        v8_PersistentBase_Script_92194::Get(&raw const (*this).m_script.base, (*this).m_isolate)
    }

    pub unsafe fn Initialize(this: *mut Self, script: v8_Local_Script_dacc5) {
        let mut tmp = Local_String_::new();
        (*this).m_hasSourceURLComment = MaybeLocal_String_::ToLocal_String_(
            &Script::SourceURL(v8_Local_Script_dacc5::op_arrow(&raw const script)),
            &raw mut tmp,
        ) && String_::Length(Local_String_::op_arrow(&raw const tmp)) > 0;
        if MaybeLocal_String_::ToLocal_String_(
            &Script::SourceMappingURL(v8_Local_Script_dacc5::op_arrow(&raw const script)),
            &raw mut tmp,
        ) {
            {
                rt::temp!(t_1, String16);
                toProtocolString(t_1.p(), (*this).m_isolate, tmp);
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_sourceMappingURL, t_1.live())
            };
        }
        (*this).m_startLine = Script::StartLine(v8_Local_Script_dacc5::op_arrow(&raw const script));
        (*this).m_startColumn = Script::StartColumn(v8_Local_Script_dacc5::op_arrow(&raw const script));
        (*this).m_endLine = Script::EndLine(v8_Local_Script_dacc5::op_arrow(&raw const script));
        (*this).m_endColumn = Script::EndColumn(v8_Local_Script_dacc5::op_arrow(&raw const script));
        (*this).m_language = v8_debugger_script_language::JavaScript;
        if Script::IsWasm(v8_Local_Script_dacc5::op_arrow(&raw const script)) {
            (*this).m_language = v8_debugger_script_language::WebAssembly;
        }
        (*this).m_isModule = Script::IsModule(v8_Local_Script_dacc5::op_arrow(&raw const script));
        let hasHash: bool = MaybeLocal_String_::ToLocal_String_(
            &Script::GetSha256Hash(v8_Local_Script_dacc5::op_arrow(&raw const script)),
            &raw mut tmp,
        ) && String_::Length(Local_String_::op_arrow(&raw const tmp)) > 0;
        if hasHash {
            {
                rt::temp!(t_2, String16);
                toProtocolString(t_2.p(), (*this).m_isolate, tmp);
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_hash, t_2.live())
            };
        }
        v8_PersistentBase_Script_92194::Reset_Script(
            &raw mut (*this).m_script.base,
            (*this).m_isolate,
            &raw const script,
        );
        v8_PersistentBase_Script_92194::AnnotateStrongRetainer(
            &raw mut (*this).m_script.base,
            kGlobalDebuggerScriptHandleLabel.p() as *const i8,
        );
        PersistentBase_ScriptSource::Reset_ScriptSource(
            &raw mut (*this).m_scriptSource.base,
            (*this).m_isolate,
            &Script::Source(v8_Local_Script_dacc5::op_arrow(&raw const script)),
        );
        PersistentBase_ScriptSource::AnnotateStrongRetainer(
            &raw mut (*this).m_scriptSource.base,
            kGlobalDebuggerScriptHandleLabel.p() as *const i8,
        );
    }

    pub unsafe fn MakeWeak(this: *mut Self) {
        v8_PersistentBase_Script_92194::SetWeak_V8DebuggerScript(
            &raw mut (*this).m_script.base,
            this,
            V8DebuggerScript_MakeWeak_Lambda::to_fn(&V8DebuggerScript_MakeWeak_Lambda { _empty: 0 }),
            weak_callback_type::kParameter,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerScript_MakeWeak_Lambda {
    pub _empty: u8,
}

impl V8DebuggerScript_MakeWeak_Lambda {
    #[inline]
    pub unsafe fn __invoke(data: *const WeakCallbackInfo_V8DebuggerScript) {
        Self::call(std::ptr::null::<Self>(), data);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const WeakCallbackInfo_V8DebuggerScript)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *const WeakCallbackInfo_V8DebuggerScript) {
        V8DebuggerScript::WeakCallback(WeakCallbackInfo_V8DebuggerScript::GetParameter(data));
    }
}

impl V8DebuggerScript {
    pub unsafe fn WeakCallback(this: *mut Self) {
        v8_PersistentBase_Script_92194::Reset(&raw mut (*this).m_script.base);
        V8DebuggerAgentImpl::ScriptCollected((*this).m_agent, this);
    }

    pub unsafe fn setSourceURL(this: *mut Self, sourceURL: *const String16) {
        if String16::length(sourceURL) > 0 {
            (*this).m_hasSourceURLComment = true;
            String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_url, sourceURL);
        }
    }

    pub unsafe fn removeWasmBreakpoint(this: *mut Self, id: i32) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::RemoveWasmBreakpoint(v8_Local_Script_dacc5::op_arrow(&Self::script(this)), id);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerScript {
    pub m_id: String16,
    pub m_url: String16,
    pub m_hasSourceURLComment: bool,
    pub m_executionContextId: i32,
    pub m_isolate: *mut Isolate,
    pub m_embedderName: String16,
    pub m_agent: *mut V8DebuggerAgentImpl,
    pub m_sourceMappingURL: String16,
    pub m_buildId: String16,
    pub m_language: V8DebuggerScript_Language,
    pub m_hadCompileError: bool,
    pub m_isModule: bool,
    pub m_hash: String16,
    pub m_startLine: i32,
    pub m_startColumn: i32,
    pub m_endLine: i32,
    pub m_endColumn: i32,
    pub m_script: v8_Global_Script_12db9,
    pub m_scriptSource: Global_ScriptSource,
}

pub type V8DebuggerScript_Language = i32;
pub mod v8_debugger_script_language {
    pub const JavaScript: i32 = 0;
    pub const WebAssembly: i32 = 1;
}

impl V8DebuggerScript {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_ScriptSource::dtor(&raw mut (*this).m_scriptSource);
        v8_Global_Script_12db9::dtor(&raw mut (*this).m_script);
        String16::dtor(&raw mut (*this).m_hash);
        String16::dtor(&raw mut (*this).m_buildId);
        String16::dtor(&raw mut (*this).m_sourceMappingURL);
        String16::dtor(&raw mut (*this).m_embedderName);
        String16::dtor(&raw mut (*this).m_url);
        String16::dtor(&raw mut (*this).m_id);
    }

    #[inline]
    pub unsafe fn scriptId(this: *const Self) -> *const String16 { &raw const (*this).m_id }

    #[inline]
    pub unsafe fn hasSourceURLComment(this: *const Self) -> bool { (*this).m_hasSourceURLComment }

    #[inline]
    pub unsafe fn sourceURL(this: *const Self) -> *const String16 { &raw const (*this).m_url }

    #[inline]
    pub unsafe fn embedderName(this: *const Self) -> *const String16 { &raw const (*this).m_embedderName }

    #[inline]
    pub unsafe fn sourceMappingURL(this: *const Self) -> *const String16 { &raw const (*this).m_sourceMappingURL }

    #[inline]
    pub unsafe fn getLanguage(this: *const Self) -> V8DebuggerScript_Language { (*this).m_language }

    #[inline]
    pub unsafe fn startLine(this: *const Self) -> i32 { (*this).m_startLine }

    #[inline]
    pub unsafe fn startColumn(this: *const Self) -> i32 { (*this).m_startColumn }

    #[inline]
    pub unsafe fn endLine(this: *const Self) -> i32 { (*this).m_endLine }

    #[inline]
    pub unsafe fn endColumn(this: *const Self) -> i32 { (*this).m_endColumn }

    #[inline]
    pub unsafe fn executionContextId(this: *const Self) -> i32 { (*this).m_executionContextId }

    #[inline]
    pub unsafe fn hadCompileError(this: *const Self) -> bool { (*this).m_hadCompileError }

    #[inline]
    pub unsafe fn isModule(this: *const Self) -> bool { (*this).m_isModule }
}
