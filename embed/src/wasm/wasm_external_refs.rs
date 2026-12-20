// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-external-refs.cc
// What libv8.so has in another form than src/wasm/wasm_external_refs.rs, or alone.

use super::*;
use crate::src::copies::base::logging::cmp_ne_impl_u32;

pub unsafe fn switch_from_the_central_stack(isolate: *mut Isolate) {
    let thread_local_top = Isolate::thread_local_top_mut(isolate);
    let active_stack = IsolateData::active_stack(Isolate::isolate_data_mut(isolate));
    let _cmp = cmp_ne_impl_u32::<usize>((*thread_local_top).c_entry_fp, 0);
    rt::check!(_cmp, v8_fatal, c"thread_local_top->c_entry_fp_ != 0");
    let secondary_stack_limit = StackMemory::jslimit(active_stack) as usize;
    (*thread_local_top).is_on_central_stack_flag = false as u8;
    let stack_guard = Isolate::stack_guard(isolate);
    StackGuard::set_stack_limit_for_stack_switching(stack_guard, secondary_stack_limit);
}

/// Drop top-most segment in the stack.
pub unsafe fn shrink_stack(isolate: *mut Isolate, current_sp: *mut rt::c_void) -> usize {
    check!(!Isolate::is_on_central_stack(isolate), c"!isolate->IsOnCentralStack()");
    let active_stack = IsolateData::active_stack(Isolate::isolate_data_mut(isolate));
    let _cmp = cmp_ne_impl_u32::<usize>(StackMemory::parent_frame_fp(active_stack), 0);
    rt::check!(_cmp, v8_fatal, c"active_stack->parent_frame_fp() != 0");
    let current_sp_addr = current_sp as usize;
    let active_segment_base = StackMemory::base(active_stack);
    let slots_size = active_segment_base.wrapping_sub(current_sp_addr);
    // The parent_frame is the partially constructed frame in the parent segment
    // that originated the stack growth, relocated to just below the return slots.
    let parent_frame_fp = StackMemory::shrink(active_stack);
    // Return slots on the parent stack are at a fixed offset above
    // parent_frame_fp.
    let dest = parent_frame_fp.wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize);
    if slots_size > 0 {
        rt::memcpy(dest as *mut rt::c_void, current_sp, slots_size);
    }
    StackGuard::set_stack_limit_for_stack_switching(
        Isolate::stack_guard(isolate),
        StackMemory::jslimit(active_stack) as usize,
    );
    parent_frame_fp
}
