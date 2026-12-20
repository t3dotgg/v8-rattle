// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::src::inspector::v8_console::V8Console;

// MemberBase always refers to the object as const object and defers to
// BasicMember on casting to the right type as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBase_CompressedPointer {
    pub raw_: CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBase_RawPointer {
    pub raw_: RawPointer,
}

impl MemberBase_CompressedPointer {
    #[inline(always)]
    pub unsafe fn new_void_ptr(value: *const rt::c_void) -> Self {
        Self { raw_: CompressedPointer::new_void_ptr(value) }
    }

    #[inline(always)]
    pub unsafe fn GetRaw(this: *const Self) -> *const rt::c_void { (*(this as *mut Self)).raw_.Load() }

    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        CompressedPointer::LoadAtomic(&raw const (*(this as *mut Self)).raw_)
    }

    #[inline(always)]
    pub unsafe fn IsCleared(this: *const Self) -> bool { (*(this as *mut Self)).raw_.IsCleared() }
}

// The basic class from which all Member classes are 'generated'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Dummy_831e {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Dummy_61b9 {
    pub base: MemberBase_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_V8Console_93c9 {
    pub base: MemberBase_CompressedPointer,
}

impl BasicMember_V8Console_93c9 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut V8Console) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut V8Console {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut V8Console
    }

    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }

    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const V8Console { Self::GetRawAtomic(this) as *const V8Console }
}

pub const kSizeOfUncompressedMember: usize = size_of::<BasicMember_Dummy_61b9>();

pub const kSizeofCompressedMember: usize = size_of::<BasicMember_Dummy_831e>();
