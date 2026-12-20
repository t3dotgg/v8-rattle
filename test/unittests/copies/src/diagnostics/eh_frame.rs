// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/eh-frame.h

use crate::src::base::memory::{ReadUnalignedValue_u16, ReadUnalignedValue_u32, ReadUnalignedValue_u8};
use crate::src::diagnostics::eh_frame::EhFrameIterator;

impl EhFrameIterator {
    #[inline]
    pub unsafe fn GetNextValue_u8(this: *mut Self) -> u8 {
        let result: u8 = ReadUnalignedValue_u8((*this).next_ as usize);
        (*this).next_ = (*this).next_.add(size_of::<u8>());
        result
    }

    #[inline]
    pub unsafe fn GetNextValue_u32(this: *mut Self) -> u32 {
        let result: u32 = ReadUnalignedValue_u32((*this).next_ as usize);
        (*this).next_ = (*this).next_.add(size_of::<u32>());
        result
    }

    #[inline]
    pub unsafe fn GetNextValue_u16(this: *mut Self) -> u16 {
        let result: u16 = ReadUnalignedValue_u16((*this).next_ as usize);
        (*this).next_ = (*this).next_.add(size_of::<u16>());
        result
    }
}
