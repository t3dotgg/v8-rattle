// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-stack.cc, src/regexp/regexp-stack.h

use std::ptr;
use crate::include::v8_internal::{KB, MB, NULL_ADDRESS};
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::INT32_SIZE;
use crate::src::copies::base::logging::cmp_eq_impl_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::mem_copy;
use rt::offset_of;

/// Maintains a per-v8thread stack area that can be used by irregexp
/// implementation for its backtracking stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScope {
    pub regexp_stack: *mut Stack,
    pub old_sp_top_delta: isize,
}

impl rt::Destroy for StackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackScope) { StackScope::destroy(this) }
}

/// TODO(426514762): Currently this entire object is sandbox-accessible as some
/// fields of it are being written to. This is unsafe though and we'll need to
/// fix this. See the addition TODOs related to https://crbug.com/426514762.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack {
    /// TODO(426514762): this buffer is being written to from generated code.
    /// We could probably just allocate dedicated OS pages for it like we do for
    /// dynamically-sized stack buffers though (see ensure_capacity).
    pub static_stack: [u8; Stack::STATIC_STACK_SIZE],
    pub thread_local: StackThreadLocal,
}
// It's at least double the slack size to ensure that we have a bit of
// breathing room before NativeRegExpMacroAssembler::grow_stack must be
// called.
const _: () = assert!(Stack::STATIC_STACK_SIZE >= (2 * Stack::STACK_LIMIT_SLACK_SIZE) as usize);
const _: () = assert!(Stack::STATIC_STACK_SIZE <= Stack::MAXIMUM_STACK_SIZE);
const _: () = assert!(Stack::MINIMUM_DYNAMIC_STACK_SIZE == 2 * Stack::STATIC_STACK_SIZE);

/// Structure holding the allocated memory, size and limit. Thread switching
/// archives and restores this struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackThreadLocal {
    /// If memory_size > 0 then
    ///  - memory, memory_top, stack_pointer must be non-nullptr
    ///  - memory_top = memory + memory_size
    ///  - memory <= stack_pointer <= memory_top
    pub memory: *mut u8,
    pub memory_top: *mut u8,
    pub memory_size: usize,
    /// TODO(426514762): this field is currently written to from generated code.
    /// Either we find a way to avoid that, or we have to move this field to
    /// it's own sandbox-accessible memory page.
    pub stack_pointer: *mut u8,
    pub limit: usize,
    /// Whether memory is owned and must be freed.
    pub owns_memory: bool,
}

impl StackThreadLocal {
    #[inline]
    pub unsafe fn construct(this: *mut Self, regexp_stack: *mut Stack) {
        (*this).memory = ptr::null_mut();
        (*this).memory_top = ptr::null_mut();
        (*this).memory_size = 0;
        (*this).stack_pointer = ptr::null_mut();
        (*this).limit = NULL_ADDRESS;
        (*this).owns_memory = false;
        Self::reset_to_static_stack(this, regexp_stack);
    }

    #[inline]
    pub unsafe fn reset_to_static_stack_if_empty(this: *mut Self, regexp_stack: *mut Stack) {
        if (*this).stack_pointer == (*this).memory_top {
            Self::reset_to_static_stack(this, regexp_stack);
        }
    }
}

impl Stack {
    pub const SLOT_SIZE: i32 = INT32_SIZE;

    /// Number of allocated locations on the stack below the limit. No sequence of
    /// pushes must be longer than this without doing a stack-limit check.
    pub const STACK_LIMIT_SLACK_SLOT_COUNT: i32 = 32;

    pub const STACK_LIMIT_SLACK_SIZE: i32 = Self::STACK_LIMIT_SLACK_SLOT_COUNT * Self::SLOT_SIZE;

    #[inline]
    pub unsafe fn stack_pointer(this: *const Self) -> usize { (*this).thread_local.stack_pointer as usize }

    #[inline]
    pub unsafe fn memory_size(this: *const Self) -> usize { (*this).thread_local.memory_size }

    /// Thread local archiving.
    #[inline]
    pub unsafe fn archive_space_per_thread() -> i32 { Self::THREAD_LOCAL_SIZE as i32 }

    #[inline]
    pub unsafe fn free_thread_resources(this: *mut Self) {
        StackThreadLocal::reset_to_static_stack(&raw mut (*this).thread_local, this);
    }

    /// Maximal size of allocated stack area.
    pub const MAXIMUM_STACK_SIZE: usize = (64 * MB) as usize;

    /// Artificial limit used when the thread-local state has been destroyed.
    pub const MEMORY_TOP: usize = usize::MAX;

    /// In addition to dynamically-allocated, variable-sized stacks, we also have
    /// a statically allocated and sized area that is used whenever no dynamic
    /// stack is allocated. This guarantees that a stack is always available and
    /// we can skip availability-checks later on.
    pub const STATIC_STACK_SIZE: usize = (1 * KB) as usize;

    /// Minimal size of dynamically-allocated stack area.
    pub const MINIMUM_DYNAMIC_STACK_SIZE: usize = (2 * KB) as usize;

    pub const THREAD_LOCAL_SIZE: usize = size_of::<StackThreadLocal>();

    /// Generated code reaches the fields of the thread-local block through
    /// these offsets from its address.
    pub const MEMORY_TOP_OFFSET: i32 = offset_of!(StackThreadLocal, memory_top) as i32;

    pub const STACK_POINTER_OFFSET: i32 = offset_of!(StackThreadLocal, stack_pointer) as i32;

    /// If the stack pointer gets below the limit, the code must grow the stack
    /// or report an out-of-stack exception. There is only a limited number of
    /// locations below the limit, so the code checks it during any sequence of
    /// pushes longer than that.
    pub const LIMIT_OFFSET: i32 = offset_of!(StackThreadLocal, limit) as i32;

    #[inline]
    pub unsafe fn thread_local_address(this: *mut Self) -> usize { &raw mut (*this).thread_local as usize }

    /// A position-independent representation of the stack pointer.
    #[inline]
    pub unsafe fn sp_top_delta(this: *const Self) -> isize {
        let result = ((*this).thread_local.stack_pointer as usize as isize)
            .wrapping_sub((*this).thread_local.memory_top as usize as isize);
        rt::dcheck!(result <= 0);
        result
    }

    /// Resets the buffer if it has grown beyond the default/minimum size and is
    /// empty.
    #[inline]
    pub unsafe fn reset_if_empty(this: *mut Self) {
        StackThreadLocal::reset_to_static_stack_if_empty(&raw mut (*this).thread_local, this);
    }
}

impl StackScope {
    // Create and delete an instance to control the life-time of a growing stack.

    /// Initializes the stack memory area if necessary.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).regexp_stack = Isolate::regexp_stack(isolate);
        (*this).old_sp_top_delta = Stack::sp_top_delta((*this).regexp_stack);
        // DCHECK(regexp_stack->is_valid());
    }

    /// Releases the stack if it has grown.
    pub unsafe fn destroy(this: *mut Self) {
        let _cmp = cmp_eq_impl_isize((*this).old_sp_top_delta, Stack::sp_top_delta((*this).regexp_stack));
        rt::check!(_cmp, v8_fatal, c"old_sp_top_delta_ == regexp_stack_->sp_top_delta()");
        Stack::reset_if_empty((*this).regexp_stack);
    }
}

impl Stack {
    /// Currently private as we need to use New/Delete instead.
    /// TODO(426514762): revert this change once its no longer needed.
    pub unsafe fn construct(this: *mut Self) {
        (*this).static_stack = [0; Self::STATIC_STACK_SIZE];
        StackThreadLocal::construct(&raw mut (*this).thread_local, this);
    }

    pub unsafe fn destroy(this: *mut Self) { StackThreadLocal::free_and_invalidate(&raw mut (*this).thread_local); }

    pub unsafe fn make() -> *mut Self {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        p
    }

    pub unsafe fn delete(instance: *mut Self) {
        if !instance.is_null() {
            Self::destroy(instance);
            rt::operator_delete(instance as *mut rt::c_void);
        }
    }

    pub unsafe fn archive_stack(this: *mut Self, to: *mut i8) -> *mut i8 {
        if !(*this).thread_local.owns_memory {
            // Force dynamic stacks prior to archiving. Any growth will do. A dynamic
            // stack is needed because stack archival & restoration rely on `memory`
            // pointing at a fixed-location backing store, whereas the static stack is
            // tied to a Stack instance.
            Self::ensure_capacity(this, (*this).thread_local.memory_size.wrapping_add(1));
            rt::dcheck!((*this).thread_local.owns_memory);
        }
        mem_copy(to as *mut rt::c_void, &raw mut (*this).thread_local as *const rt::c_void, Self::THREAD_LOCAL_SIZE);
        {
            let mut t = rt::room!(StackThreadLocal);
            StackThreadLocal::construct(&raw mut t, this);
            (*this).thread_local = t;
        }
        to.add(Self::THREAD_LOCAL_SIZE)
    }

    pub unsafe fn restore_stack(this: *mut Self, from: *mut i8) -> *mut i8 {
        mem_copy(&raw mut (*this).thread_local as *mut rt::c_void, from as *const rt::c_void, Self::THREAD_LOCAL_SIZE);
        from.add(Self::THREAD_LOCAL_SIZE)
    }
}

impl StackThreadLocal {
    pub unsafe fn reset_to_static_stack(this: *mut Self, regexp_stack: *mut Stack) {
        Self::delete_dynamic_stack(this);
        (*this).memory = &raw mut (*regexp_stack).static_stack as *mut u8;
        (*this).memory_top = (&raw mut (*regexp_stack).static_stack as *mut u8).add(Stack::STATIC_STACK_SIZE);
        (*this).memory_size = Stack::STATIC_STACK_SIZE;
        (*this).stack_pointer = (*this).memory_top;
        (*this).limit = (&raw mut (*regexp_stack).static_stack as *mut u8 as usize)
            .wrapping_add(Stack::STACK_LIMIT_SLACK_SIZE as usize);
        (*this).owns_memory = false;
    }

    pub unsafe fn free_and_invalidate(this: *mut Self) {
        Self::delete_dynamic_stack(this);
        // This stack may not be used after being freed. Just reset to invalid values
        // to ensure we don't accidentally use old memory areas.
        (*this).memory = ptr::null_mut();
        (*this).memory_top = ptr::null_mut();
        (*this).memory_size = 0;
        (*this).stack_pointer = ptr::null_mut();
        (*this).limit = Stack::MEMORY_TOP;
    }

    /// Allocates and returns new memory for a dynamic stack.
    pub unsafe fn new_dynamic_stack(size: usize) -> *mut u8 {
        let new_memory = new_array::<u8>(size);
        new_memory
    }

    /// If a dynamic stack is used, delete its memory.
    pub unsafe fn delete_dynamic_stack(this: *mut Self) {
        if (*this).owns_memory {
            delete_array((*this).memory);
        }
    }
}

impl Stack {
    pub unsafe fn ensure_capacity(this: *mut Self, mut size: usize) -> usize {
        if size > Self::MAXIMUM_STACK_SIZE {
            return NULL_ADDRESS;
        }
        if (*this).thread_local.memory_size < size {
            if size < Self::MINIMUM_DYNAMIC_STACK_SIZE {
                size = Self::MINIMUM_DYNAMIC_STACK_SIZE;
            }
            let new_memory = StackThreadLocal::new_dynamic_stack(size);
            if (*this).thread_local.memory_size > 0 {
                // Copy original memory into top of new memory.
                mem_copy(
                    new_memory.add(size).offset(((*this).thread_local.memory_size as isize).wrapping_neg())
                        as *mut rt::c_void,
                    (*this).thread_local.memory as *const rt::c_void,
                    (*this).thread_local.memory_size,
                );
                StackThreadLocal::delete_dynamic_stack(&raw mut (*this).thread_local);
            }
            let delta = Self::sp_top_delta(this);
            (*this).thread_local.memory = new_memory;
            (*this).thread_local.memory_top = new_memory.add(size);
            (*this).thread_local.memory_size = size;
            (*this).thread_local.stack_pointer = (*this).thread_local.memory_top.offset(delta);
            (*this).thread_local.limit = (new_memory as usize).wrapping_add(Self::STACK_LIMIT_SLACK_SIZE as usize);
            (*this).thread_local.owns_memory = true;
        }
        (*this).thread_local.memory_top as usize
    }
}
