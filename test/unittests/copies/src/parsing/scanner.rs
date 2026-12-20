// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner.h

use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::test_::unittests::copies::lib::__algorithm::find_if::{
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_1570d,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_3b0e5,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_da58e,
};
use crate::test_::unittests::parser::scanner_streams_unittest::{
    ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
    ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda,
};

impl Utf16CharacterStream {
    // Returns and advances past the next UTF-16 code unit in the input stream
    // that meets the checks requirement. If there are no more code units it
    // returns kEndOfInput.
    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_77_6e591(
        this: *mut Self,
        mut check: ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda,
    ) -> u32 {
        loop {
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_1570d(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_7981b { check: &raw mut check },
            );
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_77_4d9d1(
        this: *mut Self,
        mut check: ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
    ) -> u32 {
        loop {
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_da58e(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_b0596 { check: &raw mut check },
            );
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_77_b6c83(
        this: *mut Self,
        mut check: ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    ) -> u32 {
        loop {
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_3b0e5(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_a5445 { check: &raw mut check },
            );
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_7981b {
    pub check: *mut ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_a5445 {
    pub check: *mut ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_b0596 {
    pub check: *mut ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
}

impl internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_7981b {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda::call((*this).check, c0_ as i32)
    }
}

impl internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_b0596 {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda::call((*this).check, c0_ as i32)
    }
}

impl internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_a5445 {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda::call((*this).check, c0_ as i32)
    }
}
