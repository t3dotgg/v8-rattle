// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frames-inl.h, src/execution/frames.cc, src/execution/frames.h
// What libv8.so has in another form than src/execution/frames.rs, or alone.

use super::*;
use crate::src::copies::base::logging::cmp_ne_impl_u32;

pub static RETURN_ADDRESS_LOCATION_RESOLVER: rt::Global<Option<unsafe extern "C" fn(usize) -> usize>> =
    rt::Global::new(None);

impl StackFrame {
    /// Sets a callback function for return-address rewriting profilers
    /// to resolve the location of a return address to the location of the
    /// profiler's stashed return address.
    pub unsafe fn set_return_address_location_resolver(resolver: Option<unsafe extern "C" fn(usize) -> usize>) {
        *RETURN_ADDRESS_LOCATION_RESOLVER.p() = resolver;
    }
}

impl TypedFrame {
    pub unsafe fn unwind_wasm_return_from_segment(this: *const Self, state: *mut StackFrameState) {
        if V8_FLAGS.wasm_growable_stacks.to_bool()
            && !StackFrameIteratorBase::wasm_stack((*this).base.base.iterator).is_null()
            && (*state).fp != NULL_ADDRESS
            && *(*state).pc_address != NULL_ADDRESS
        {
            let mut raw_pc = *(*state).pc_address;
            let trampoline =
                Builtins::EntryOf(builtin::WasmReturnFromSegment, StackFrame::isolate(this as *const StackFrame));
            let mut current_fp = StackFrame::fp(this as *const StackFrame);
            while raw_pc == trampoline {
                let old_fp = StackMemory::get_parent_segment_old_fp(
                    StackFrameIteratorBase::wasm_stack((*this).base.base.iterator),
                    current_fp,
                );
                let _cmp = cmp_ne_impl_u32::<usize>(old_fp, 0);
                rt::check!(_cmp, v8_fatal, c"old_fp != 0");
                (*state).pc_address = StackFrame::resolve_return_address_location(
                    old_fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize,
                );
                raw_pc = *(*state).pc_address;
                current_fp = old_fp;
            }
            if current_fp != StackFrame::fp(this as *const StackFrame) {
                (*state).sp = current_fp.wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize);
            }
        }
    }
}
