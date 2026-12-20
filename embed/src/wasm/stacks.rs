// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/stacks.cc, src/wasm/stacks.h
// What libv8.so has in another form than src/wasm/stacks.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl StackMemory {
    /// This constructor allocates a new stack segment.
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ManagedResource) = ManagedResource::new();
        (*this).owned = true;
        (*this).jmpbuf = JumpBuffer::new();
        (*this).central_stack_sp = NULL_ADDRESS;
        (*this).stack_switch_info = StackSwitchInfo::new();
        (*this).first_segment = std::ptr::null_mut::<StackMemoryStackSegment>();
        (*this).active_segment = std::ptr::null_mut::<StackMemoryStackSegment>();
        (*this).current_cont = <Tagged<WasmContinuationObject>>::new();
        (*this).func_ref = <Tagged<WasmFuncRef>>::new();
        (*this).stack_obj = <Tagged<WasmStackObject>>::new();
        (*this).param_types = ConstVector::<CanonicalValueType>::new();
        (*this).arg_buffer = NULL_ADDRESS;
        (*this).num_bound_args = 0;
        (*this).signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        (*this).wasm_code = std::ptr::null_mut::<WasmCode>();
        (*this).contains_only_old_pointers = false;
        (*this).id = AtomicBaseTrue::<i32>::fetch_add(NEXT_ID.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST);
        let js_stack_size_kb = V8_FLAGS.wasm_stack_switching_stack_size.to_i32() as usize;
        // v8_flags.stack_size is a size of the central stack and maximum
        // size of a secondary stack to grow.
        let size_limit = V8_FLAGS.stack_size.to_i32() as usize;
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
        let initial_size = size_limit
            .min(js_stack_size_kb.wrapping_add(Self::js_growable_stack_limit_margin_kb() as usize))
            .wrapping_mul(KB as usize);
        let p = rt::operator_new(size_of::<StackMemoryStackSegment>()) as *mut StackMemoryStackSegment;
        StackMemoryStackSegment::construct(p, rt::div(round_up_usize(initial_size, page_size as isize), page_size));
        (*this).first_segment = p;
        (*this).active_segment = (*this).first_segment;
        (*this).size = (*(*this).first_segment).size;
        (*this).limit = (*(*this).first_segment).limit;
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(
                c"Allocate stack #%d (limit: %p, base: %p, size: %zu)\n".as_ptr(),
                rt::va!((*this).id, (*this).limit, (*this).limit.add((*this).size), (*this).size),
            );
        }
    }
}

impl StackMemoryStackSegment {
    pub unsafe fn construct(this: *mut Self, pages: usize) {
        (*this).next_segment = std::ptr::null_mut::<Self>();
        (*this).prev_segment = std::ptr::null_mut::<Self>();
        (*this).parent_frame_fp = 0;
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
        (*this).size = pages.wrapping_mul(page_size);
        // Reserve one guard page before and after the stack memory.
        (*this).limit = ((**(allocator as *const *const PageAllocatorVtable)).allocate_pages)(
            allocator,
            std::ptr::null_mut::<rt::c_void>(),
            (*this).size.wrapping_add(2usize.wrapping_mul(page_size)),
            ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator),
            PageAllocatorPermission::NoAccess as u32,
        ) as *mut u8;
        if (*this).limit.is_null()
            || !set_permissions_void(
                allocator,
                (*this).limit.add(page_size) as *mut rt::c_void,
                (*this).size,
                PageAllocatorPermission::ReadWrite,
            )
        {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"StackMemory::StackSegment::StackSegment".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        (*this).limit = (*this).limit.add(page_size);
    }

    pub unsafe fn destroy(this: *mut Self) {
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
        if !((**(allocator as *const *const PageAllocatorVtable)).decommit_pages)(
            allocator,
            (*this).limit.offset((page_size as isize).wrapping_neg()) as *mut rt::c_void,
            (*this).size.wrapping_add(2usize.wrapping_mul(page_size)),
        ) {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Decommit stack memory".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
    }
}

impl StackMemory {
    pub unsafe fn grow(this: *mut Self, parent_frame_fp: usize, mut min_size: usize) -> bool {
        while !(*(*this).active_segment).next_segment.is_null()
            && (*(*(*this).active_segment).next_segment).size < min_size
        {
            // If the next segment is too small to fit the evicted frame, remove it.
            let to_delete = (*(*this).active_segment).next_segment;
            (*(*this).active_segment).next_segment = (*(*(*this).active_segment).next_segment).next_segment;
            if !(*(*this).active_segment).next_segment.is_null() {
                (*(*(*this).active_segment).next_segment).prev_segment = (*this).active_segment;
            }
            if !to_delete.is_null() {
                StackMemoryStackSegment::destroy(to_delete);
                rt::operator_delete(to_delete as *mut rt::c_void);
            }
        }
        if !(*(*this).active_segment).next_segment.is_null() {
            (*this).active_segment = (*(*this).active_segment).next_segment;
        } else {
            let allocator = get_platform_page_allocator();
            let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
            let size_limit = round_up_x_i32(V8_FLAGS.stack_size.to_i32().wrapping_mul(KB), page_size as isize) as usize;
            let room_to_grow = round_down_usize(size_limit.wrapping_sub((*this).size), page_size as isize);
            min_size = round_up_usize(min_size, page_size as isize);
            if room_to_grow < min_size {
                if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
                    print_f(c"Stack #%d reached the grow limit %zu bytes\n".as_ptr(), rt::va!((*this).id, size_limit));
                }
                return false;
            }
            let new_size = *clamp::<usize>(
                &2usize.wrapping_mul((*(*this).active_segment).size),
                &raw const min_size,
                &raw const room_to_grow,
            );
            let new_segment = rt::operator_new(size_of::<StackMemoryStackSegment>()) as *mut StackMemoryStackSegment;
            StackMemoryStackSegment::construct(new_segment, rt::div(new_size, page_size));
            (*new_segment).prev_segment = (*this).active_segment;
            (*(*this).active_segment).next_segment = new_segment;
            (*this).active_segment = new_segment;
        }
        (*(*this).active_segment).parent_frame_fp = parent_frame_fp;
        (*this).size = (*this).size.wrapping_add((*(*this).active_segment).size);
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(
                c"Grow stack #%d by %zu bytes (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(
                    (*this).id,
                    (*(*this).active_segment).size,
                    (*(*this).active_segment).limit,
                    (*(*this).active_segment).limit.add((*(*this).active_segment).size)
                ),
            );
        }
        true
    }
}
