// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::member::MemberBase_CompressedPointer;
use crate::samples::cppgc::hello_world::Rope;

// The basic class from which all Member classes are 'generated'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Rope_0d43 {
    pub base: MemberBase_CompressedPointer,
}

impl BasicMember_Rope_0d43 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Rope) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase_CompressedPointer::IsCleared(this as *const MemberBase_CompressedPointer)
    }

    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Rope { Self::Get(this) }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut Rope {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut Rope
    }

    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }

    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const Rope { Self::GetRawAtomic(this) as *const Rope }
}
