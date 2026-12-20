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

use crate::include::v8_inspector::{StringBuffer, V8InspectorClient};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{String, WriteFlags};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::src::debug::debug_interface::{
    DisassemblyCollector, GetSourceOffsetMode, Script, ScriptSource, WasmScript, WasmScriptDebugSymbols,
    reset_blackboxed_state_cache,
};
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType, Location};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{to_protocol_string, to_string16, to_string_view, to_v8_string};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::utils::sha_256::{SIZE_OF_SHA256_DIGEST, sha256_hash};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerScript {
    pub m_id: String16,
    pub m_url: String16,
    pub m_has_source_url_comment: bool,
    pub m_execution_context_id: i32,
    pub m_isolate: *mut Isolate,
    pub m_embedder_name: String16,
    pub m_agent: *mut V8DebuggerAgentImpl,
    pub m_source_mapping_url: String16,
    pub m_build_id: String16,
    pub m_language: V8DebuggerScriptLanguage,
    pub m_had_compile_error: bool,
    pub m_is_module: bool,
    pub m_hash: String16,
    pub m_start_line: i32,
    pub m_start_column: i32,
    pub m_end_line: i32,
    pub m_end_column: i32,
    pub m_script: Global<Script>,
    pub m_script_source: Global<ScriptSource>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum V8DebuggerScriptLanguage {
    JavaScript,
    WebAssembly,
}

impl V8DebuggerScript {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Global::<ScriptSource>::destroy(&raw mut (*this).m_script_source);
        Global::<Script>::destroy(&raw mut (*this).m_script);
        String16::destroy(&raw mut (*this).m_hash);
        String16::destroy(&raw mut (*this).m_build_id);
        String16::destroy(&raw mut (*this).m_source_mapping_url);
        String16::destroy(&raw mut (*this).m_embedder_name);
        String16::destroy(&raw mut (*this).m_url);
        String16::destroy(&raw mut (*this).m_id);
    }

    #[inline]
    pub unsafe fn script_id(this: *const Self) -> *const String16 { &raw const (*this).m_id }

    #[inline]
    pub unsafe fn has_source_url_comment(this: *const Self) -> bool { (*this).m_has_source_url_comment }

    #[inline]
    pub unsafe fn source_url(this: *const Self) -> *const String16 { &raw const (*this).m_url }

    #[inline]
    pub unsafe fn embedder_name(this: *const Self) -> *const String16 { &raw const (*this).m_embedder_name }

    #[inline]
    pub unsafe fn source_mapping_url(this: *const Self) -> *const String16 { &raw const (*this).m_source_mapping_url }

    #[inline]
    pub unsafe fn get_language(this: *const Self) -> V8DebuggerScriptLanguage { (*this).m_language }

    #[inline]
    pub unsafe fn start_line(this: *const Self) -> i32 { (*this).m_start_line }

    #[inline]
    pub unsafe fn start_column(this: *const Self) -> i32 { (*this).m_start_column }

    #[inline]
    pub unsafe fn end_line(this: *const Self) -> i32 { (*this).m_end_line }

    #[inline]
    pub unsafe fn end_column(this: *const Self) -> i32 { (*this).m_end_column }

    #[inline]
    pub unsafe fn execution_context_id(this: *const Self) -> i32 { (*this).m_execution_context_id }

    #[inline]
    pub unsafe fn had_compile_error(this: *const Self) -> bool { (*this).m_had_compile_error }

    #[inline]
    pub unsafe fn is_module(this: *const Self) -> bool { (*this).m_is_module }
}

rt::forward!(V8DebuggerScript as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub static GLOBAL_DEBUGGER_SCRIPT_HANDLE_LABEL: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"DevTools debugger"));

pub unsafe fn calculate_hash(ret: *mut String16, isolate: *mut Isolate, source: Local<String>) {
    let length = String::length(Local::<String>::arrow(&raw const source)) as u32;
    rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)) as *mut u16));
    String::write(Local::<String>::arrow(&raw const source), isolate, 0, length, buffer.get(), WriteFlags::NONE as i32);
    let size_in_bytes: usize = size_of::<u16>() * length as usize;
    let data = buffer.get() as *const u8;
    rt::local!(hash, [u8; SIZE_OF_SHA256_DIGEST]);
    sha256_hash(data as *const rt::c_void, size_in_bytes, hash as *mut u8);
    rt::object!(formatted_hash = String16Builder::construct());
    for i in 0..SIZE_OF_SHA256_DIGEST {
        String16Builder::append_unsigned_as_hex_u8(formatted_hash, *(hash as *mut u8).add(i));
    }
    String16Builder::to_string(ret, formatted_hash);
}

impl V8DebuggerScript {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        script: Local<Script>,
        had_compile_error: bool,
        execution_context_id: i32,
        agent: *mut V8DebuggerAgentImpl,
        client: *mut V8InspectorClient,
    ) {
        String16::from_integer(&raw mut (*this).m_id, Script::id(Local::<Script>::arrow(&raw const script)));
        Self::get_script_url(&raw mut (*this).m_url, isolate, script, client);
        (*this).m_has_source_url_comment = false;
        (*this).m_execution_context_id = execution_context_id;
        (*this).m_isolate = isolate;
        Self::get_script_name(&raw mut (*this).m_embedder_name, isolate, script, client);
        (*this).m_agent = agent;
        (*this).m_source_mapping_url = String16::new();
        (*this).m_build_id = String16::new();
        (*this).m_had_compile_error = had_compile_error;
        (*this).m_is_module = false;
        (*this).m_hash = String16::new();
        (*this).m_start_line = 0;
        (*this).m_start_column = 0;
        (*this).m_end_line = 0;
        (*this).m_end_column = 0;
        (*this).m_script = Global::<Script>::new();
        (*this).m_script_source = Global::<ScriptSource>::new();
        Self::initialize(this, script);
    }

    pub unsafe fn source(ret: *mut String16, this: *const Self, pos: usize, len: usize) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut v8_source = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &ScriptSource::java_script_code(Local::<ScriptSource>::arrow(&PersistentBase::<ScriptSource>::get(
                &raw const (*this).m_script_source.base,
                (*this).m_isolate,
            ))),
            &raw mut v8_source,
        ) {
            *ret = String16::new();
            return;
        }
        if pos >= String::length(Local::<String>::arrow(&raw const v8_source)) as usize {
            *ret = String16::new();
            return;
        }
        let substring_length =
            len.min((String::length(Local::<String>::arrow(&raw const v8_source)) as usize).wrapping_sub(pos));
        rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(substring_length, 0)) as *mut u16));
        String::write(
            Local::<String>::arrow(&raw const v8_source),
            (*this).m_isolate,
            pos as u32,
            substring_length as u32,
            buffer.get(),
            WriteFlags::NONE as i32,
        );
        String16::construct_with_size(ret, buffer.get(), substring_length);
    }

    pub unsafe fn get_wasm_bytecode(ret: *mut Maybe<vector<u8, allocator<u8>>>, this: *const Self, max_size: usize) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        ScriptSource::get_wasm_bytecode(
            ret,
            Local::<ScriptSource>::arrow(&PersistentBase::<ScriptSource>::get(
                &raw const (*this).m_script_source.base,
                (*this).m_isolate,
            )),
            max_size,
        );
    }

    pub unsafe fn get_debug_symbols(
        ret: *mut vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>,
        this: *const Self,
    ) {
        let script = Self::script(this);
        if !Script::is_wasm(Local::<Script>::arrow(&raw const script)) {
            *ret = vector::<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>::new();
            return;
        }
        WasmScript::get_debug_symbols(ret, WasmScript::cast(Local::<Script>::deref(&raw const script)));
    }

    pub unsafe fn disassemble(
        this: *const Self,
        collector: *mut DisassemblyCollector,
        function_body_offsets: *mut vector<i32, allocator<i32>>,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let script = Self::script(this);
        WasmScript::disassemble(
            WasmScript::cast(Local::<Script>::deref(&raw const script)),
            collector,
            function_body_offsets,
        );
    }

    pub unsafe fn code_offset(this: *const Self) -> i32 {
        if Script::is_wasm(Local::<Script>::arrow(&Self::script(this))) {
            return WasmScript::code_offset(WasmScript::cast(Local::<Script>::deref(&Self::script(this))));
        }
        0
    }

    pub unsafe fn length(this: *const Self) -> i32 {
        ScriptSource::length(Local::<ScriptSource>::arrow(&PersistentBase::<ScriptSource>::get(
            &raw const (*this).m_script_source.base,
            (*this).m_isolate,
        ))) as i32
    }

    pub unsafe fn set_source_mapping_url(this: *mut Self, source_mapping_url: *const String16) {
        String16::assign(&raw mut (*this).m_source_mapping_url, source_mapping_url);
    }

    pub unsafe fn get_possible_breakpoints(
        this: *mut Self,
        start: *const Location,
        end: *const Location,
        restrict_to_function: bool,
        locations: *mut vector<BreakLocation, allocator<BreakLocation>>,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let script = PersistentBase::<Script>::get(&raw const (*this).m_script.base, (*this).m_isolate);
        rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, all_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
        if !Script::get_possible_breakpoints(
            Local::<Script>::arrow(&raw const script),
            start,
            end,
            restrict_to_function,
            &raw mut all_locations,
        ) {
            return false;
        }
        if vector::<BreakLocation, allocator<BreakLocation>>::empty(&raw const all_locations) {
            return true;
        }
        let mut current = *vector::<BreakLocation, allocator<BreakLocation>>::index_mut(&raw mut all_locations, 0);
        let mut i: usize = 1;
        while i < vector::<BreakLocation, allocator<BreakLocation>>::size(&raw const all_locations) {
            if Location::get_line_number(vector::<BreakLocation, allocator<BreakLocation>>::index_mut(
                &raw mut all_locations,
                i,
            ) as *const Location)
                == Location::get_line_number(&raw const current.base)
                && Location::get_column_number(vector::<BreakLocation, allocator<BreakLocation>>::index_mut(
                    &raw mut all_locations,
                    i,
                ) as *const Location)
                    == Location::get_column_number(&raw const current.base)
            {
                if !matches!(
                    (*vector::<BreakLocation, allocator<BreakLocation>>::index_mut(&raw mut all_locations, i)).type_(),
                    BreakLocationType::CommonBreakLocation
                ) {
                    // debugger can returns more then one break location at the same
                    // source location, e.g. foo() - in this case there are two break
                    // locations before foo: for statement and for function call, we can
                    // merge them for inspector and report only one with call type.
                    current = *vector::<BreakLocation, allocator<BreakLocation>>::index_mut(&raw mut all_locations, i);
                }
            } else {
                // we assume that returned break locations are sorted.
                vector::<BreakLocation, allocator<BreakLocation>>::push_back_copy(locations, current);
                current = *vector::<BreakLocation, allocator<BreakLocation>>::index_mut(&raw mut all_locations, i);
            }
            i += 1;
        }
        vector::<BreakLocation, allocator<BreakLocation>>::push_back_copy(locations, current);
        true
    }

    pub unsafe fn reset_blackboxed_state_cache(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        reset_blackboxed_state_cache(
            (*this).m_isolate,
            PersistentBase::<Script>::get(&raw const (*this).m_script.base, (*this).m_isolate),
        );
    }

    pub unsafe fn offset(this: *const Self, line_number: i32, column_number: i32) -> Maybe<i32> {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        {
            rt::local!(t, Location);
            Script::get_source_offset(
                Local::<Script>::arrow(&PersistentBase::<Script>::get(
                    &raw const (*this).m_script.base,
                    (*this).m_isolate,
                )),
                {
                    Location::construct_with_line_number(t, line_number, column_number);
                    t
                },
                GetSourceOffsetMode::Strict,
            )
        }
    }

    pub unsafe fn location(this: *const Self, offset: i32) -> Location {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::get_source_location(
            Local::<Script>::arrow(&PersistentBase::<Script>::get(&raw const (*this).m_script.base, (*this).m_isolate)),
            offset,
        )
    }

    pub unsafe fn set_breakpoint(
        this: *const Self,
        condition: *const String16,
        location: *mut Location,
        id: *mut i32,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::set_breakpoint(
            Local::<Script>::arrow(&Self::script(this)),
            to_v8_string((*this).m_isolate, condition),
            location,
            id,
        )
    }

    pub unsafe fn set_instrumentation_breakpoint(this: *const Self, id: *mut i32) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::set_instrumentation_breakpoint(Local::<Script>::arrow(&Self::script(this)), id)
    }

    pub unsafe fn hash(this: *const Self) -> *const String16 {
        if !String16::is_empty(&raw const (*(this as *mut Self)).m_hash) {
            return &raw const (*(this as *mut Self)).m_hash;
        }
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut v8_source = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &ScriptSource::java_script_code(Local::<ScriptSource>::arrow(&PersistentBase::<ScriptSource>::get(
                &raw const (*this).m_script_source.base,
                (*this).m_isolate,
            ))),
            &raw mut v8_source,
        ) {
            v8_source = String::empty((*this).m_isolate);
        }
        {
            rt::temp!(t, String16);
            calculate_hash(t.p(), (*this).m_isolate, v8_source);
            String16::assign_move(&raw mut (*(this as *mut Self)).m_hash, t.live());
        }
        &raw const (*(this as *mut Self)).m_hash
    }

    pub unsafe fn build_id(ret: *mut String16, this: *const Self) {
        if !String16::is_empty(&raw const (*(this as *mut Self)).m_build_id) {
            *ret = String16::new_copy(&raw const (*(this as *mut Self)).m_build_id);
            return;
        }
        let script = Self::script(this);
        if matches!((*this).m_language, V8DebuggerScriptLanguage::WebAssembly) {
            let maybe_build_id =
                WasmScript::get_module_build_id(WasmScript::cast(Local::<Script>::deref(&raw const script)));
            if Maybe::<span<u8, *const u8>>::is_just_2(&raw const maybe_build_id) {
                let build_id = Maybe::<span<u8, *const u8>>::from_just_3(&raw const maybe_build_id);
                rt::object!(build_id_formatter = String16Builder::construct());
                for i in 0..build_id.size() {
                    String16Builder::append_unsigned_as_hex_u8(build_id_formatter, *build_id.index(i));
                }
                {
                    rt::temp!(t, String16);
                    String16Builder::to_string(t.p(), build_id_formatter);
                    String16::assign_move(&raw mut (*(this as *mut Self)).m_build_id, t.live());
                }
            }
        }
        if matches!((*this).m_language, V8DebuggerScriptLanguage::JavaScript) {
            let mut debug_id = Local::<String>::new();
            if MaybeLocal::<String>::to_local(
                &Script::debug_id(Local::<Script>::arrow(&raw const script)),
                &raw mut debug_id,
            ) {
                {
                    rt::temp!(t, String16);
                    to_protocol_string(t.p(), (*this).m_isolate, debug_id);
                    String16::assign_move(&raw mut (*(this as *mut Self)).m_build_id, t.live());
                }
            }
        }
        *ret = String16::new_copy(&raw const (*(this as *mut Self)).m_build_id);
    }

    pub unsafe fn set_build_id(this: *mut Self, build_id: *const String16) {
        String16::assign(&raw mut (*this).m_build_id, build_id);
    }

    pub unsafe fn get_script_url(
        ret: *mut String16,
        isolate: *mut Isolate,
        script: Local<Script>,
        client: *mut V8InspectorClient,
    ) {
        let mut source_url = Local::<String>::new();
        if MaybeLocal::<String>::to_local(
            &Script::source_url(Local::<Script>::arrow(&raw const script)),
            &raw mut source_url,
        ) && String::length(Local::<String>::arrow(&raw const source_url)) > 0
        {
            to_protocol_string(ret, isolate, source_url);
            return;
        }
        Self::get_script_name(ret, isolate, script, client);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_script_name(
        ret: *mut String16,
        isolate: *mut Isolate,
        script: Local<Script>,
        client: *mut V8InspectorClient,
    ) {
        let mut v8_name = Local::<String>::new();
        if MaybeLocal::<String>::to_local(&Script::name(Local::<Script>::arrow(&raw const script)), &raw mut v8_name)
            && String::length(Local::<String>::arrow(&raw const v8_name)) > 0
        {
            rt::object!(String16, name = to_protocol_string(isolate, v8_name));
            rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = V8InspectorClient::dyn_resource_name_to_url(client, &to_string_view(name)));
            if url.to_bool() {
                to_string16(ret, &StringBuffer::string(url.arrow()));
            } else {
                *ret = String16::new_copy(name);
            }
            return;
        }
        *ret = String16::new();
    }

    pub unsafe fn script(this: *const Self) -> Local<Script> {
        PersistentBase::<Script>::get(&raw const (*this).m_script.base, (*this).m_isolate)
    }

    pub unsafe fn initialize(this: *mut Self, script: Local<Script>) {
        let mut tmp = Local::<String>::new();
        (*this).m_has_source_url_comment = MaybeLocal::<String>::to_local(
            &Script::source_url(Local::<Script>::arrow(&raw const script)),
            &raw mut tmp,
        ) && String::length(Local::<String>::arrow(&raw const tmp)) > 0;
        if MaybeLocal::<String>::to_local(
            &Script::source_mapping_url(Local::<Script>::arrow(&raw const script)),
            &raw mut tmp,
        ) {
            {
                rt::temp!(t, String16);
                to_protocol_string(t.p(), (*this).m_isolate, tmp);
                String16::assign_move(&raw mut (*this).m_source_mapping_url, t.live());
            }
        }
        (*this).m_start_line = Script::start_line(Local::<Script>::arrow(&raw const script));
        (*this).m_start_column = Script::start_column(Local::<Script>::arrow(&raw const script));
        (*this).m_end_line = Script::end_line(Local::<Script>::arrow(&raw const script));
        (*this).m_end_column = Script::end_column(Local::<Script>::arrow(&raw const script));
        (*this).m_language = V8DebuggerScriptLanguage::JavaScript;
        if Script::is_wasm(Local::<Script>::arrow(&raw const script)) {
            (*this).m_language = V8DebuggerScriptLanguage::WebAssembly;
        }
        (*this).m_is_module = Script::is_module(Local::<Script>::arrow(&raw const script));
        let has_hash = MaybeLocal::<String>::to_local(
            &Script::get_sha256_hash(Local::<Script>::arrow(&raw const script)),
            &raw mut tmp,
        ) && String::length(Local::<String>::arrow(&raw const tmp)) > 0;
        if has_hash {
            {
                rt::temp!(t, String16);
                to_protocol_string(t.p(), (*this).m_isolate, tmp);
                String16::assign_move(&raw mut (*this).m_hash, t.live());
            }
        }
        PersistentBase::<Script>::reset_with_isolate(
            &raw mut (*this).m_script.base,
            (*this).m_isolate,
            &raw const script,
        );
        PersistentBase::<Script>::annotate_strong_retainer(
            &raw mut (*this).m_script.base,
            GLOBAL_DEBUGGER_SCRIPT_HANDLE_LABEL.p() as *const i8,
        );
        PersistentBase::<ScriptSource>::reset_with_isolate(
            &raw mut (*this).m_script_source.base,
            (*this).m_isolate,
            &Script::source(Local::<Script>::arrow(&raw const script)),
        );
        PersistentBase::<ScriptSource>::annotate_strong_retainer(
            &raw mut (*this).m_script_source.base,
            GLOBAL_DEBUGGER_SCRIPT_HANDLE_LABEL.p() as *const i8,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_weak(this: *mut Self) {
        PersistentBase::<Script>::set_weak_with_parameter::<Self>(
            &raw mut (*this).m_script.base,
            this,
            Some(|data: *const WeakCallbackInfo<Self>| {
                Self::weak_callback(<WeakCallbackInfo<Self>>::get_parameter(data));
            }),
            WeakCallbackType::Parameter,
        );
    }

    pub unsafe fn weak_callback(this: *mut Self) {
        PersistentBase::<Script>::reset(&raw mut (*this).m_script.base);
        V8DebuggerAgentImpl::script_collected((*this).m_agent, this);
    }

    pub unsafe fn set_source_url(this: *mut Self, source_url: *const String16) {
        if String16::length(source_url) > 0 {
            (*this).m_has_source_url_comment = true;
            String16::assign(&raw mut (*this).m_url, source_url);
        }
    }

    pub unsafe fn remove_wasm_breakpoint(this: *mut Self, id: i32) {
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        Script::remove_wasm_breakpoint(Local::<Script>::arrow(&Self::script(this)), id);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_debugger_script.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
