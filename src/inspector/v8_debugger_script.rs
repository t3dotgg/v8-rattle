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
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{String, WriteFlags};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerScript {
    pub m_id: String16,
    pub m_url: String16,
    pub m_has_source_url_comment: bool,
    pub m_execution_context_id: i32,
    pub m_isolate: Ptr<Isolate>,
    pub m_embedder_name: String16,
    pub m_agent: Ptr<V8DebuggerAgentImpl>,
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
    pub unsafe fn destroy(&self) {
        self.m_script_source.destroy();
        self.m_script.destroy();
        self.m_hash.destroy();
        self.m_build_id.destroy();
        self.m_source_mapping_url.destroy();
        self.m_embedder_name.destroy();
        self.m_url.destroy();
        self.m_id.destroy();
    }

    #[inline]
    pub unsafe fn script_id(&self) -> Ptr<String16> { self.m_id.p() }

    #[inline]
    pub unsafe fn has_source_url_comment(&self) -> bool { self.m_has_source_url_comment }

    #[inline]
    pub unsafe fn source_url(&self) -> Ptr<String16> { self.m_url.p() }

    #[inline]
    pub unsafe fn embedder_name(&self) -> Ptr<String16> { self.m_embedder_name.p() }

    #[inline]
    pub unsafe fn source_mapping_url(&self) -> Ptr<String16> { self.m_source_mapping_url.p() }

    #[inline]
    pub unsafe fn get_language(&self) -> V8DebuggerScriptLanguage { self.m_language }

    #[inline]
    pub unsafe fn start_line(&self) -> i32 { self.m_start_line }

    #[inline]
    pub unsafe fn start_column(&self) -> i32 { self.m_start_column }

    #[inline]
    pub unsafe fn end_line(&self) -> i32 { self.m_end_line }

    #[inline]
    pub unsafe fn end_column(&self) -> i32 { self.m_end_column }

    #[inline]
    pub unsafe fn execution_context_id(&self) -> i32 { self.m_execution_context_id }

    #[inline]
    pub unsafe fn had_compile_error(&self) -> bool { self.m_had_compile_error }

    #[inline]
    pub unsafe fn is_module(&self) -> bool { self.m_is_module }
}

pub static GLOBAL_DEBUGGER_SCRIPT_HANDLE_LABEL: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"DevTools debugger"));

pub unsafe fn calculate_hash(ret: Ptr<String16>, isolate: Ptr<Isolate>, source: Local<String>) {
    let length = source.length() as u32;
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
        buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
            rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)).cast()
        )
    );
    source.write(isolate, 0, length, buffer.get(), WriteFlags::NONE as i32);
    let size_in_bytes: usize = size_of::<u16>() * length as usize;
    let data = buffer.get().cast::<u8>();
    rt::local!(hash, [u8; SIZE_OF_SHA256_DIGEST]);
    sha256_hash(data.cast(), size_in_bytes, hash.cast());
    rt::object!(formatted_hash = String16Builder::construct());
    for i in 0..SIZE_OF_SHA256_DIGEST {
        formatted_hash.append_unsigned_as_hex_u8(*hash.cast::<u8>().add(i));
    }
    formatted_hash.to_string(ret);
}

impl V8DebuggerScript {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        script: Local<Script>,
        had_compile_error: bool,
        execution_context_id: i32,
        agent: Ptr<V8DebuggerAgentImpl>,
        client: Ptr<V8InspectorClient>,
    ) {
        String16::from_integer(self.m_id.p(), script.id());
        Self::get_script_url(self.m_url.p(), isolate, script, client);
        self.m().m_has_source_url_comment = false;
        self.m().m_execution_context_id = execution_context_id;
        self.m().m_isolate = isolate;
        Self::get_script_name(self.m_embedder_name.p(), isolate, script, client);
        self.m().m_agent = agent;
        self.m().m_source_mapping_url = String16::new();
        self.m().m_build_id = String16::new();
        self.m().m_had_compile_error = had_compile_error;
        self.m().m_is_module = false;
        self.m().m_hash = String16::new();
        self.m().m_start_line = 0;
        self.m().m_start_column = 0;
        self.m().m_end_line = 0;
        self.m().m_end_column = 0;
        self.m().m_script = Global::<Script>::new();
        self.m().m_script_source = Global::<ScriptSource>::new();
        self.initialize(script);
    }

    pub unsafe fn source(&self, ret: Ptr<String16>, pos: usize, len: usize) {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        let mut v8_source = Local::<String>::new();
        if !self.m_script_source.get(self.m_isolate).java_script_code().to_local(v8_source.p()) {
            *ret.m() = String16::new();
            return;
        }
        if pos >= v8_source.length() as usize {
            *ret.m() = String16::new();
            return;
        }
        let substring_length = len.min((v8_source.length() as usize).wrapping_sub(pos));
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
            buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
                rt::operator_new_array(rt::array_size::<u16>(substring_length, 0)).cast()
            )
        );
        v8_source.write(self.m_isolate, pos as u32, substring_length as u32, buffer.get(), WriteFlags::NONE as i32);
        ret.construct_with_size(buffer.get(), substring_length);
    }

    pub unsafe fn get_wasm_bytecode(&self, ret: Ptr<Maybe<vector<u8, allocator<u8>>>>, max_size: usize) {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        self.m_script_source.get(self.m_isolate).get_wasm_bytecode(ret, max_size);
    }

    pub unsafe fn get_debug_symbols(
        &self,
        ret: Ptr<vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>>,
    ) {
        let script = self.script();
        if !script.is_wasm() {
            *ret.m() = vector::new();
            return;
        }
        WasmScript::cast(script.deref()).get_debug_symbols(ret);
    }

    pub unsafe fn disassemble(
        &self,
        collector: Ptr<DisassemblyCollector>,
        function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
    ) {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        let script = self.script();
        // DCHECK(script->is_wasm());
        WasmScript::cast(script.deref()).disassemble(collector, function_body_offsets);
    }

    pub unsafe fn code_offset(&self) -> i32 {
        if self.script().is_wasm() {
            return WasmScript::cast(self.script().deref()).code_offset();
        }
        0
    }

    pub unsafe fn length(&self) -> i32 { self.m_script_source.get(self.m_isolate).length() as i32 }

    pub unsafe fn set_source_mapping_url(&self, source_mapping_url: Ptr<String16>) {
        self.m_source_mapping_url.assign(source_mapping_url);
    }

    pub unsafe fn get_possible_breakpoints(
        &self,
        start: Ptr<Location>,
        end: Ptr<Location>,
        restrict_to_function: bool,
        locations: Ptr<vector<BreakLocation, allocator<BreakLocation>>>,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        let script = self.m_script.get(self.m_isolate);
        rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, all_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
        if !script.get_possible_breakpoints(start, end, restrict_to_function, all_locations.p()) {
            return false;
        }
        if all_locations.empty() {
            return true;
        }
        let mut current = *all_locations.index_mut(0);
        let mut i: usize = 1;
        while i < all_locations.size() {
            if all_locations.index_mut(i).get_line_number() == current.get_line_number()
                && all_locations.index_mut(i).get_column_number() == current.get_column_number()
            {
                if !matches!(all_locations.index_mut(i).type_(), BreakLocationType::CommonBreakLocation) {
                    // DCHECK(allLocations[i].type() == v8::debug::CallBreakLocation || allLocations[i].type() ==
                    //     v8::debug::ReturnBreakLocation);
                    // debugger can returns more then one break location at the same
                    // source location, e.g. foo() - in this case there are two break
                    // locations before foo: for statement and for function call, we can
                    // merge them for inspector and report only one with call type.
                    current = *all_locations.index_mut(i);
                }
            } else {
                // we assume that returned break locations are sorted.
                // DCHECK(allLocations[i].get_line_number() > current.get_line_number() || (allLocations[i].get_column_number() >=
                //     current.get_column_number() && allLocations[i].get_line_number() == current.get_line_number()));
                locations.push_back_copy(current);
                current = *all_locations.index_mut(i);
            }
            i += 1;
        }
        locations.push_back_copy(current);
        true
    }

    pub unsafe fn reset_blackboxed_state_cache(&self) {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        reset_blackboxed_state_cache(self.m_isolate, self.m_script.get(self.m_isolate));
    }

    pub unsafe fn offset(&self, line_number: i32, column_number: i32) -> Maybe<i32> {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::local!(t, Location);
        self.m_script.get(self.m_isolate).get_source_offset(
            {
                t.construct_with_line_number(line_number, column_number);
                t
            },
            GetSourceOffsetMode::Strict,
        )
    }

    pub unsafe fn location(&self, offset: i32) -> Location {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        self.m_script.get(self.m_isolate).get_source_location(offset)
    }

    pub unsafe fn set_breakpoint(&self, condition: Ptr<String16>, location: Ptr<Location>, id: Ptr<i32>) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        self.script().set_breakpoint(to_v8_string(self.m_isolate, condition), location, id)
    }

    pub unsafe fn set_instrumentation_breakpoint(&self, id: Ptr<i32>) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        self.script().set_instrumentation_breakpoint(id)
    }

    pub unsafe fn hash(&self) -> Ptr<String16> {
        if !self.m_hash.is_empty() {
            return self.m_hash.p();
        }
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        let mut v8_source = Local::<String>::new();
        if !self.m_script_source.get(self.m_isolate).java_script_code().to_local(v8_source.p()) {
            v8_source = String::empty(self.m_isolate);
        }
        {
            rt::object!(String16, t = calculate_hash(self.m_isolate, v8_source));
            self.m_hash.assign_move(t);
        }
        rt::dcheck!(!self.m_hash.is_empty());
        self.m_hash.p()
    }

    pub unsafe fn build_id(&self, ret: Ptr<String16>) {
        if !self.m_build_id.is_empty() {
            *ret.m() = String16::new_copy(self.m_build_id.p());
            return;
        }
        let script = self.script();
        if matches!(self.m_language, V8DebuggerScriptLanguage::WebAssembly) {
            let maybe_build_id = WasmScript::cast(script.deref()).get_module_build_id();
            if maybe_build_id.is_just_2() {
                let build_id = maybe_build_id.from_just_2();
                rt::object!(build_id_formatter = String16Builder::construct());
                for i in 0..build_id.size() {
                    build_id_formatter.append_unsigned_as_hex_u8(*build_id.index(i));
                }
                rt::object!(String16, t = build_id_formatter.to_string());
                self.m_build_id.assign_move(t);
            }
        }
        if matches!(self.m_language, V8DebuggerScriptLanguage::JavaScript) {
            let mut debug_id = Local::<String>::new();
            if script.debug_id().to_local(debug_id.p()) {
                rt::object!(String16, t = to_protocol_string(self.m_isolate, debug_id));
                self.m_build_id.assign_move(t);
            }
        }
        *ret.m() = String16::new_copy(self.m_build_id.p());
    }

    pub unsafe fn set_build_id(&self, build_id: Ptr<String16>) { self.m_build_id.assign(build_id); }

    pub unsafe fn get_script_url(
        ret: Ptr<String16>,
        isolate: Ptr<Isolate>,
        script: Local<Script>,
        client: Ptr<V8InspectorClient>,
    ) {
        let mut source_url = Local::<String>::new();
        if script.source_url().to_local(source_url.p()) && source_url.length() > 0 {
            to_protocol_string(ret, isolate, source_url);
            return;
        }
        Self::get_script_name(ret, isolate, script, client);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_script_name(
        ret: Ptr<String16>,
        isolate: Ptr<Isolate>,
        script: Local<Script>,
        client: Ptr<V8InspectorClient>,
    ) {
        let mut v8_name = Local::<String>::new();
        if script.name().to_local(v8_name.p()) && v8_name.length() > 0 {
            rt::object!(String16, name = to_protocol_string(isolate, v8_name));
            rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = client.dyn_resource_name_to_url(Ptr::to(&mut to_string_view(name))));
            if url.to_bool() {
                to_string16(ret, Ptr::to(&mut url.string()));
            } else {
                *ret.m() = String16::new_copy(name);
            }
            return;
        }
        *ret.m() = String16::new();
    }

    pub unsafe fn script(&self) -> Local<Script> { self.m_script.get(self.m_isolate) }

    pub unsafe fn initialize(&self, script: Local<Script>) {
        let mut tmp = Local::<String>::new();
        self.m().m_has_source_url_comment = script.source_url().to_local(tmp.p()) && tmp.length() > 0;
        if script.source_mapping_url().to_local(tmp.p()) {
            rt::object!(String16, t = to_protocol_string(self.m_isolate, tmp));
            self.m_source_mapping_url.assign_move(t);
        }
        self.m().m_start_line = script.start_line();
        self.m().m_start_column = script.start_column();
        self.m().m_end_line = script.end_line();
        self.m().m_end_column = script.end_column();
        self.m().m_language = V8DebuggerScriptLanguage::JavaScript;
        if script.is_wasm() {
            self.m().m_language = V8DebuggerScriptLanguage::WebAssembly;
        }
        self.m().m_is_module = script.is_module();
        let has_hash = script.get_sha256_hash().to_local(tmp.p()) && tmp.length() > 0;
        if has_hash {
            rt::object!(String16, t = to_protocol_string(self.m_isolate, tmp));
            self.m_hash.assign_move(t);
        }
        self.m_script.reset_with_isolate(self.m_isolate, script.p());
        self.m_script.annotate_strong_retainer(GLOBAL_DEBUGGER_SCRIPT_HANDLE_LABEL.p().cast());
        self.m_script_source.reset_with_isolate(self.m_isolate, Ptr::to(&mut script.source()));
        self.m_script_source.annotate_strong_retainer(GLOBAL_DEBUGGER_SCRIPT_HANDLE_LABEL.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_weak(&self) {
        self.m_script.set_weak_with_parameter::<Self>(
            self.p(),
            Some(|data: *const WeakCallbackInfo<Self>| {
                let data = Ptr::new(data);
                data.get_parameter().weak_callback();
            }),
            WeakCallbackType::Parameter,
        );
    }

    pub unsafe fn weak_callback(&self) {
        self.m_script.reset();
        self.m_agent.script_collected(self.p());
    }

    pub unsafe fn set_source_url(&self, source_url: Ptr<String16>) {
        if source_url.length() > 0 {
            self.m().m_has_source_url_comment = true;
            self.m_url.assign(source_url);
        }
    }

    pub unsafe fn remove_wasm_breakpoint(&self, id: i32) {
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        self.script().remove_wasm_breakpoint(id);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_debugger_script.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
