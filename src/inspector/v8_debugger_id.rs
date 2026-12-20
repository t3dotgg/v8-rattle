// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-id.cc, src/inspector/v8-debugger-id.h

use crate::include::v8_inspector;
use crate::include::v8_inspector::StringBuffer;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::utility::{make_pair, make_pair_2, pair};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{string_buffer_from, to_string16};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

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
    pub unsafe fn construct(this: *mut Self, pair: pair<isize, isize>) {
        (*this).m_first = pair.first;
        (*this).m_second = pair.second;
    }

    pub unsafe fn to_string(this: *const Self) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        rt::temp!(t, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_4, String16);
        rt::temp!(t_5, String16);
        String16::add(
            t_5.p(),
            {
                String16::add(
                    t_2.p(),
                    {
                        String16::from_integer64(t.p(), (*this).m_first);
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_3.p(), c".".as_ptr());
                        t_3.live()
                    },
                );
                t_2.live()
            },
            {
                String16::from_integer64(t_4.p(), (*this).m_second);
                t_4.live()
            },
        );
        string_buffer_from(t_5.live())
    }

    pub unsafe fn is_valid(this: *const Self) -> bool { (*this).m_first != 0 || (*this).m_second != 0 }

    pub unsafe fn pair(this: *const Self) -> pair<isize, isize> {
        make_pair_2::<isize, isize>((*this).m_first, (*this).m_second)
    }
}

impl V8DebuggerId {
    pub unsafe fn construct(this: *mut Self, pair: pair<isize, isize>) {
        v8_inspector::V8DebuggerId::construct(&raw mut (*this).m_debugger_id, pair);
    }

    pub unsafe fn generate(inspector: *mut V8InspectorImpl) -> Self {
        rt::local!(
            v = Self::construct(make_pair::<isize, isize>(
                V8InspectorImpl::generate_unique_id(inspector),
                V8InspectorImpl::generate_unique_id(inspector)
            ))
        );
        *v
    }

    pub unsafe fn construct_from_string16(this: *mut Self, debugger_id: *const String16) {
        (*this).m_debugger_id = v8_inspector::V8DebuggerId::new();
        let dot = b'.' as u16;
        let pos = String16::find_u16(debugger_id, dot, 0);
        if pos == String16::NOT_FOUND {
            return;
        }
        let mut ok = false;
        let first: isize = {
            rt::temp!(t, String16);
            String16::substring(t.p(), debugger_id, 0, pos);
            String16::to_integer64(t.live(), &raw mut ok)
        };
        if !ok {
            return;
        }
        let second: isize = {
            rt::temp!(t, String16);
            String16::substring(t.p(), debugger_id, pos + 1, (2147483647u32 * 2 + 1) as usize);
            String16::to_integer64(t.live(), &raw mut ok)
        };
        if !ok {
            return;
        }
        {
            let mut t = rt::room!(v8_inspector::V8DebuggerId);
            v8_inspector::V8DebuggerId::construct(&raw mut t, make_pair::<isize, isize>(first, second));
            (*this).m_debugger_id = t;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn to_string(ret: *mut String16, this: *const Self) {
        to_string16(
            ret,
            &StringBuffer::string(
                rt::scoped(v8_inspector::V8DebuggerId::to_string(&raw const (*this).m_debugger_id)).0.arrow(),
            ),
        );
    }

    pub unsafe fn is_valid(this: *const Self) -> bool {
        v8_inspector::V8DebuggerId::is_valid(&raw const (*this).m_debugger_id)
    }

    pub unsafe fn pair(this: *const Self) -> pair<isize, isize> {
        v8_inspector::V8DebuggerId::pair(&raw const (*this).m_debugger_id)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_debugger_id.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
