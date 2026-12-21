// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-id.cc, src/inspector/v8-debugger-id.h
// What libv8.so has in another form than src/inspector/v8_debugger_id.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringBufferVtable, StringView};

pub unsafe fn v8_debugger_id_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    v8_inspector::V8DebuggerId::construct(
        rt::this(Ptr::new(i0 as *mut v8_inspector::V8DebuggerId)),
        rt::from_c_words::<pair<isize, isize>, 2>([i1, i2]),
    );
    0
}

pub unsafe fn v8_debugger_id_to_string_for_cxx(i0: usize) -> usize {
    let r = v8_inspector::V8DebuggerId::to_string(rt::this(Ptr::new(i0 as *mut v8_inspector::V8DebuggerId)));
    let w_r = rt::c_words::<unique_ptr<StringBuffer, default_delete<StringBuffer>>, 1>(r);
    w_r[0]
}

pub unsafe fn v8_debugger_id_is_valid_for_cxx(i0: usize) -> usize {
    let r = v8_inspector::V8DebuggerId::is_valid(rt::this(Ptr::new(i0 as *mut v8_inspector::V8DebuggerId)));
    r as usize
}

pub unsafe fn v8_debugger_id_pair_for_cxx(i0: usize) -> [usize; 2] {
    let r = v8_inspector::V8DebuggerId::pair(rt::this(Ptr::new(i0 as *mut v8_inspector::V8DebuggerId)));
    rt::c_words::<pair<isize, isize>, 2>(r)
}

impl V8DebuggerId {
    pub unsafe fn to_string(&self, ret: Ptr<String16>) {
        rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, t = self.m_debugger_id.to_string());
        let object = t.arrow();
        to_string16(
            ret,
            Ptr::to(&mut rt::same_bytes::<_, StringView>(((*object.cast::<Ptr<StringBufferVtable>>()).string)(
                object.raw(),
            ))),
        );
    }
}
