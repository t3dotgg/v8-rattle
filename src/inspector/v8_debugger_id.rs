// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-id.cc, src/inspector/v8-debugger-id.h

use crate::include::v8_inspector;
use crate::include::v8_inspector::StringBuffer;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::utility::{make_pair, make_pair_3, pair};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{string_buffer_from, to_string16};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerId {
    pub m_debugger_id: v8_inspector::V8DebuggerId,
}

impl V8DebuggerId {
    #[inline]
    pub unsafe fn new() -> Self { Self { m_debugger_id: v8_inspector::V8DebuggerId::new() } }

    #[inline]
    pub unsafe fn to_v8_debugger_id(self) -> v8_inspector::V8DebuggerId { self.m_debugger_id }
}

impl v8_inspector::V8DebuggerId {
    pub unsafe fn construct(&self, pair: pair<isize, isize>) {
        self.m().m_first = pair.first;
        self.m().m_second = pair.second;
    }

    pub unsafe fn to_string(&self) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        rt::object!(t = String16::from_integer64(self.m_first));
        rt::temp!(t_3, String16);
        rt::object!(
            String16,
            t_2 = (*t).add({
                t_3.p().construct_from_str(c".".p());
                t_3.live()
            })
        );
        rt::temp!(t_4, String16);
        rt::object!(
            String16,
            t_5 = (*t_2).add({
                String16::from_integer64(t_4.p(), self.m_second);
                t_4.live()
            })
        );
        string_buffer_from(t_5)
    }

    pub unsafe fn is_valid(&self) -> bool { self.m_first != 0 || self.m_second != 0 }

    pub unsafe fn pair(&self) -> pair<isize, isize> { make_pair_3(self.m_first, self.m_second) }
}

impl V8DebuggerId {
    pub unsafe fn construct(&self, pair: pair<isize, isize>) { self.m_debugger_id.construct(pair); }

    pub unsafe fn generate(inspector: Ptr<V8InspectorImpl>) -> Self {
        rt::local!(
            v = Self::construct(make_pair::<isize, isize, _, _, _, _>(
                inspector.generate_unique_id(),
                inspector.generate_unique_id()
            ))
        );
        *v
    }

    pub unsafe fn construct_from_string16(&self, debugger_id: Ptr<String16>) {
        self.m().m_debugger_id = v8_inspector::V8DebuggerId::new();
        let dot = b'.' as u16;
        let pos = debugger_id.find_u16(dot, 0);
        if pos == String16::NOT_FOUND {
            return;
        }
        let mut ok = false;
        let first: isize = {
            rt::object!(String16, t = debugger_id.substring(0, pos));
            t.to_integer64(ok.p())
        };
        if !ok {
            return;
        }
        let second: isize = {
            rt::object!(String16, t = debugger_id.substring(pos + 1, (2147483647u32 * 2 + 1) as usize));
            t.to_integer64(ok.p())
        };
        if !ok {
            return;
        }
        let t = rt::room!(v8_inspector::V8DebuggerId);
        t.construct(make_pair::<Ptr<isize>, Ptr<isize>, _, _, _, _>(first, second));
        self.m().m_debugger_id = t;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn to_string(&self, ret: Ptr<String16>) {
        to_string16(ret, Ptr::to(&mut rt::scoped(self.m_debugger_id.to_string()).0.string()));
    }

    pub unsafe fn is_valid(&self) -> bool { self.m_debugger_id.is_valid() }

    pub unsafe fn pair(&self) -> pair<isize, isize> { self.m_debugger_id.pair() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_debugger_id.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
