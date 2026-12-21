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
// What libv8.so has in another form than src/inspector/v8_debugger_script.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringBufferVtable, StringView, V8InspectorClientVtable};

impl V8DebuggerScript {
    pub unsafe fn get_script_name(
        ret: Ptr<String16>,
        isolate: Ptr<Isolate>,
        script: Local<Script>,
        client: Ptr<V8InspectorClient>,
    ) {
        let mut v8_name = Local::<String>::new();
        if script.name().to_local(v8_name.p()) && v8_name.length() > 0 {
            rt::object!(String16, name = to_protocol_string(isolate, v8_name));
            rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, url = rt::same_bytes(((*client.cast::<Ptr<V8InspectorClientVtable>>()).resource_name_to_url)(client.raw(), Ptr::to(&mut to_string_view(name)).raw())));
            if url.to_bool() {
                let object = url.arrow();
                to_string16(
                    ret,
                    Ptr::to(&mut rt::same_bytes::<_, StringView>(
                        ((*object.cast::<Ptr<StringBufferVtable>>()).string)(object.raw()),
                    )),
                );
            } else {
                *ret.m() = String16::new_copy(name);
            }
            return;
        }
        *ret.m() = String16::new();
    }

    pub unsafe fn make_weak(&self) {
        self.m_script.set_weak_with_parameter_v8_debugger_script(
            self.p(),
            Some(|data: *const WeakCallbackInfo<Self>| {
                let data = Ptr::new(data);
                data.get_parameter().weak_callback();
            }),
            WeakCallbackType::Parameter,
        );
    }
}
