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
    pub unsafe fn construct(&self) {
        *self.p().cast::<ManagedResource>().m() = ManagedResource::new();
        self.m().owned = true;
        self.m().jmpbuf = JumpBuffer::new();
        self.m().central_stack_sp = NULL_ADDRESS;
        self.m().stack_switch_info = StackSwitchInfo::new();
        self.m().first_segment = Ptr::null();
        self.m().active_segment = Ptr::null();
        self.m().current_cont = <Tagged<WasmContinuationObject>>::new();
        self.m().func_ref = <Tagged<WasmFuncRef>>::new();
        self.m().stack_obj = <Tagged<WasmStackObject>>::new();
        self.m().param_types = Vector::<CanonicalValueType>::new();
        self.m().arg_buffer = NULL_ADDRESS;
        self.m().num_bound_args = 0;
        self.m().signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        self.m().wasm_code = Ptr::null();
        self.m().contains_only_old_pointers = false;
        self.m().id = NEXT_ID.p().fetch_add(1, MEMORY_ORDER_SEQ_CST);
        let js_stack_size_kb = V8_FLAGS.wasm_stack_switching_stack_size.to_value() as usize;
        // v8_flags.stack_size is a size of the central stack and maximum
        // size of a secondary stack to grow.
        let size_limit = V8_FLAGS.stack_size.to_value() as usize;
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(allocator.raw());
        let initial_size = size_limit
            .min(js_stack_size_kb.wrapping_add(Self::js_growable_stack_limit_margin_kb() as usize))
            .wrapping_mul(KB as usize);
        let p = rt::operator_new(size_of::<StackMemoryStackSegment>()).cast::<StackMemoryStackSegment>();
        p.construct(rt::div(round_up_usize(initial_size, page_size as isize), page_size));
        self.m().first_segment = p;
        self.m().active_segment = self.first_segment;
        self.m().size = self.first_segment.size;
        self.m().limit = self.first_segment.limit;
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
            printf(
                c"Allocate stack #%d (limit: %p, base: %p, size: %zu)\n".p(),
                rt::va!(self.id, self.limit, self.limit.add(self.size), self.size),
            );
        }
    }
}

impl StackMemoryStackSegment {
    pub unsafe fn construct(&self, pages: usize) {
        self.m().next_segment = Ptr::null();
        self.m().prev_segment = Ptr::null();
        self.m().parent_frame_fp = 0;
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(allocator.raw());
        self.m().size = pages.wrapping_mul(page_size);
        // Reserve one guard page before and after the stack memory.
        self.m().limit = Ptr::new(((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_pages)(
            allocator.raw(),
            ptr::null_mut(),
            self.size.wrapping_add(2usize.wrapping_mul(page_size)),
            ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(allocator.raw()),
            PageAllocatorPermission::NoAccess as u32,
        ) as *mut u8);
        if self.limit.is_null()
            || !set_permissions_void(
                allocator,
                self.limit.add(page_size).cast(),
                self.size,
                PageAllocatorPermission::ReadWrite,
            )
        {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"StackMemory::StackSegment::StackSegment".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        self.m().limit = self.limit.add(page_size);
    }

    pub unsafe fn destroy(&self) {
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(allocator.raw());
        if !((*allocator.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
            allocator.raw(),
            self.limit.offset((page_size as isize).wrapping_neg()).raw() as *mut rt::c_void,
            self.size.wrapping_add(2usize.wrapping_mul(page_size)),
        ) {
            V8::fatal_process_out_of_memory(Ptr::null(), c"Decommit stack memory".p(), NO_OOM_DETAILS.p());
        }
    }
}

impl StackMemory {
    pub unsafe fn grow(&self, parent_frame_fp: usize, mut min_size: usize) -> bool {
        while !self.active_segment.next_segment.is_null() && self.active_segment.next_segment.size < min_size {
            // If the next segment is too small to fit the evicted frame, remove it.
            let to_delete = self.active_segment.next_segment;
            self.active_segment.m().next_segment = self.active_segment.next_segment.next_segment;
            if !self.active_segment.next_segment.is_null() {
                self.active_segment.next_segment.m().prev_segment = self.active_segment;
            }
            if !to_delete.is_null() {
                to_delete.destroy();
                rt::operator_delete(to_delete.cast::<rt::c_void>());
            }
        }
        if !self.active_segment.next_segment.is_null() {
            self.m().active_segment = self.active_segment.next_segment;
        } else {
            let allocator = get_platform_page_allocator();
            let page_size: usize =
                ((*allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(allocator.raw());
            let size_limit =
                round_up_value_i32(V8_FLAGS.stack_size.to_value().wrapping_mul(KB), page_size as isize) as usize;
            let room_to_grow = round_down_usize(size_limit.wrapping_sub(self.size), page_size as isize);
            min_size = round_up_usize(min_size, page_size as isize);
            if room_to_grow < min_size {
                if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
                    printf(c"Stack #%d reached the grow limit %zu bytes\n".p(), rt::va!(self.id, size_limit));
                }
                return false;
            }
            let new_size =
                *clamp(Ptr::to(&mut 2usize.wrapping_mul(self.active_segment.size)), min_size.p(), room_to_grow.p());
            let new_segment = rt::operator_new(size_of::<StackMemoryStackSegment>()).cast::<StackMemoryStackSegment>();
            new_segment.construct(rt::div(new_size, page_size));
            new_segment.m().prev_segment = self.active_segment;
            self.active_segment.m().next_segment = new_segment;
            self.m().active_segment = new_segment;
        }
        self.active_segment.m().parent_frame_fp = parent_frame_fp;
        self.m().size = self.size.wrapping_add(self.active_segment.size);
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
            printf(
                c"Grow stack #%d by %zu bytes (limit: %p, base: %p)\n".p(),
                rt::va!(
                    self.id,
                    self.active_segment.size,
                    self.active_segment.limit,
                    self.active_segment.limit.add(self.active_segment.size)
                ),
            );
        }
        true
    }
}
