// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-id.cc, src/inspector/v8-debugger-id.h

use crate::include::v8_inspector::{StringBuffer, StringBuffer_vtable};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_StringBuffer;
use crate::src::copies::lib::__utility::pair::{
    __Cr_make_pair_isize_ref_isize_ref_isize_ref_isize_ref_525_64dd3,
    __Cr_make_pair_isize_ref_isize_ref_isize_ref_isize_ref_525_e357a, make_pair_isize_isize, pair_isize_isize,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{StringBufferFrom, toString16};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

impl crate::include::v8_inspector::V8DebuggerId {
    pub unsafe fn ctor(this: *mut Self, pair: pair_isize_isize) {
        (*this).m_first = pair.first;
        (*this).m_second = pair.second;
    }

    pub unsafe fn toString(this: *const Self) -> unique_ptr_StringBuffer {
        rt::temp!(t_3, String16);
        rt::temp!(t_4, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_5, String16);
        rt::temp!(t_1, String16);
        String16::op_add(
            t_1.p(),
            {
                String16::op_add(
                    t_2.p(),
                    {
                        String16::fromInteger64(t_3.p(), (*this).m_first);
                        t_3.live()
                    },
                    {
                        String16::ctor_i8_ptr(t_4.p(), c".".as_ptr());
                        t_4.live()
                    },
                );
                t_2.live()
            },
            {
                String16::fromInteger64(t_5.p(), (*this).m_second);
                t_5.live()
            },
        );
        StringBufferFrom(t_1.live())
    }

    pub unsafe fn isValid(this: *const Self) -> bool { (*this).m_first != 0 || (*this).m_second != 0 }

    pub unsafe fn pair(this: *const Self) -> pair_isize_isize {
        __Cr_make_pair_isize_ref_isize_ref_isize_ref_isize_ref_525_e357a((*this).m_first, (*this).m_second)
    }
}

impl V8DebuggerId {
    pub unsafe fn ctor_pair_isize_isize(this: *mut Self, pair: pair_isize_isize) {
        crate::include::v8_inspector::V8DebuggerId::ctor(&raw mut (*this).m_debugger_id, pair);
    }

    // static
    pub unsafe fn generate(inspector: *mut V8InspectorImpl) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor_pair_isize_isize(
            &raw mut v_1,
            make_pair_isize_isize(
                V8InspectorImpl::generateUniqueId(inspector),
                V8InspectorImpl::generateUniqueId(inspector),
            ),
        );
        v_1
    }

    pub unsafe fn ctor(this: *mut Self, debuggerId: *const String16) {
        (*this).m_debugger_id = crate::include::v8_inspector::V8DebuggerId::new();
        let dot = b'.' as u16;
        let pos = String16::find(debuggerId, dot, 0);
        if pos == String16::kNotFound {
            return;
        }
        let mut ok: bool = false;
        let first: isize = {
            rt::temp!(t_1, String16);
            String16::substring(t_1.p(), debuggerId, 0, pos);
            String16::toInteger64(t_1.live(), &raw mut ok)
        };
        if !ok {
            return;
        }
        let second: isize = {
            rt::temp!(t_2, String16);
            String16::substring(t_2.p(), debuggerId, pos.wrapping_add(1), (2147483647u32 * 2 + 1) as usize);
            String16::toInteger64(t_2.live(), &raw mut ok)
        };
        if !ok {
            return;
        }
        {
            let mut t_3 = rt::room!(crate::include::v8_inspector::V8DebuggerId);
            crate::include::v8_inspector::V8DebuggerId::ctor(
                &raw mut t_3,
                __Cr_make_pair_isize_ref_isize_ref_isize_ref_isize_ref_525_64dd3(first, second),
            );
            (*this).m_debugger_id = t_3;
        }
    }

    pub unsafe fn toString(ret: *mut String16, this: *const Self) {
        {
            rt::temp!(t_2, unique_ptr_StringBuffer);
            *t_2.p() = crate::include::v8_inspector::V8DebuggerId::toString(&raw const (*this).m_debugger_id);
            let this_1 = (*t_2.live()).op_arrow() as *const StringBuffer;
            toString16(ret, &((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1));
        }
    }

    pub unsafe fn isValid(this: *const Self) -> bool {
        crate::include::v8_inspector::V8DebuggerId::isValid(&raw const (*this).m_debugger_id)
    }

    pub unsafe fn pair(this: *const Self) -> pair_isize_isize {
        crate::include::v8_inspector::V8DebuggerId::pair(&raw const (*this).m_debugger_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerId {
    pub m_debugger_id: crate::include::v8_inspector::V8DebuggerId,
}

impl V8DebuggerId {
    #[inline]
    pub unsafe fn new() -> Self { Self { m_debugger_id: crate::include::v8_inspector::V8DebuggerId::new() } }

    #[inline]
    pub unsafe fn toV8DebuggerId(self) -> crate::include::v8_inspector::V8DebuggerId { self.m_debugger_id }
}
