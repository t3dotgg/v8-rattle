// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frames-inl.h, src/execution/frames.cc, src/execution/frames.h
// What libv8.so has in another form than src/execution/frames.rs, or alone.

use super::*;

pub static RETURN_ADDRESS_LOCATION_RESOLVER: rt::Global<Option<unsafe extern "C" fn(usize) -> usize>> =
    rt::Global::new(None);

impl StackFrame {
    /// Sets a callback function for return-address rewriting profilers
    /// to resolve the location of a return address to the location of the
    /// profiler's stashed return address.
    pub unsafe fn set_return_address_location_resolver(resolver: Option<unsafe extern "C" fn(usize) -> usize>) {
        *RETURN_ADDRESS_LOCATION_RESOLVER.p().m() = resolver;
    }
}
