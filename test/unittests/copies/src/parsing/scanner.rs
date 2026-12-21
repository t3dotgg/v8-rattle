// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner.h

use crate::lib::algorithm::find_if_u16;
use crate::src::parsing::scanner::FindWithClosure;
use crate::test_::unittests::parser::scanner_streams_unittest::{
    ScannerStreamsTestAdvanceMatchAdvanceUntilTestTestBodyClosure,
    ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestTestBodyClosure,
    ScannerStreamsTestUtf8AdvanceUntilTestTestBodyClosure,
};
use rt::{Place as _, Ptr, Text as _};

impl FindWithClosure<ScannerStreamsTestUtf8AdvanceUntilTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> {
        find_if_u16(start, end, move |raw_c0_: u16| -> bool {
            let c0_ = raw_c0_ as u32;
            self.check.call(c0_ as i32)
        })
    }
}

impl FindWithClosure<ScannerStreamsTestAdvanceMatchAdvanceUntilTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> {
        find_if_u16(start, end, move |raw_c0_: u16| -> bool {
            let c0_ = raw_c0_ as u32;
            self.check.call(c0_ as i32)
        })
    }
}

impl FindWithClosure<ScannerStreamsTestUtf8AdvanceUntilOverChunkBoundariesTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call(&self, start: Ptr<u16>, end: Ptr<u16>) -> Ptr<u16> {
        find_if_u16(start, end, move |raw_c0_: u16| -> bool {
            let c0_ = raw_c0_ as u32;
            self.check.call(c0_ as i32)
        })
    }
}
