// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-stack.cc, src/regexp/regexp-stack.h

use crate::include::v8_internal::{KB, MB, NULL_ADDRESS};
use crate::src::base::logging::check_eq;
use crate::src::common::globals::INT32_SIZE;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::mem_copy;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Maintains a per-v8thread stack area that can be used by irregexp
/// implementation for its backtracking stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScope {
    pub regexp_stack: Ptr<Stack>,
    pub old_sp_top_delta: isize,
}

impl rt::Destroy for StackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackScope) { StackScope::destroy(&*this) }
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
    pub memory: Ptr<u8>,
    pub memory_top: Ptr<u8>,
    pub memory_size: usize,
    /// TODO(426514762): this field is currently written to from generated code.
    /// Either we find a way to avoid that, or we have to move this field to
    /// it's own sandbox-accessible memory page.
    pub stack_pointer: Ptr<u8>,
    pub limit: usize,
    /// Whether memory is owned and must be freed.
    pub owns_memory: bool,
}

impl StackThreadLocal {
    #[inline]
    pub unsafe fn construct(&self, regexp_stack: Ptr<Stack>) {
        self.m().memory = Ptr::null();
        self.m().memory_top = Ptr::null();
        self.m().memory_size = 0;
        self.m().stack_pointer = Ptr::null();
        self.m().limit = NULL_ADDRESS;
        self.m().owns_memory = false;
        self.reset_to_static_stack(regexp_stack);
    }

    #[inline]
    pub unsafe fn reset_to_static_stack_if_empty(&self, regexp_stack: Ptr<Stack>) {
        if self.stack_pointer == self.memory_top {
            self.reset_to_static_stack(regexp_stack);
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
    pub unsafe fn stack_pointer(&self) -> usize { self.thread_local.stack_pointer.raw() as usize }

    #[inline]
    pub unsafe fn memory_size(&self) -> usize { self.thread_local.memory_size }

    /// Thread local archiving.
    #[inline]
    pub unsafe fn archive_space_per_thread() -> i32 { Self::THREAD_LOCAL_SIZE as i32 }

    #[inline]
    pub unsafe fn free_thread_resources(&self) { self.thread_local.reset_to_static_stack(self.p()); }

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
    pub unsafe fn thread_local_address(&self) -> usize { self.thread_local.p().raw() as usize }

    /// A position-independent representation of the stack pointer.
    #[inline]
    pub unsafe fn sp_top_delta(&self) -> isize {
        let result = (self.thread_local.stack_pointer.raw() as usize as isize)
            .wrapping_sub(self.thread_local.memory_top.raw() as usize as isize);
        rt::dcheck!(result <= 0);
        result
    }

    /// Resets the buffer if it has grown beyond the default/minimum size and is
    /// empty.
    #[inline]
    pub unsafe fn reset_if_empty(&self) { self.thread_local.reset_to_static_stack_if_empty(self.p()); }
}

impl StackScope {
    // Create and delete an instance to control the life-time of a growing stack.

    /// Initializes the stack memory area if necessary.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().regexp_stack = isolate.regexp_stack();
        self.m().old_sp_top_delta = self.regexp_stack.sp_top_delta();
        // DCHECK(regexp_stack->is_valid());
    }

    /// Releases the stack if it has grown.
    pub unsafe fn destroy(&self) {
        check_eq!(
            self.old_sp_top_delta,
            self.regexp_stack.sp_top_delta(),
            c"old_sp_top_delta_ == regexp_stack_->sp_top_delta()"
        );
        self.regexp_stack.reset_if_empty();
    }
}

impl Stack {
    /// Currently private as we need to use New/Delete instead.
    /// TODO(426514762): revert this change once its no longer needed.
    pub unsafe fn construct(&self) {
        self.m().static_stack = [0; Self::STATIC_STACK_SIZE];
        self.thread_local.construct(self.p());
    }

    pub unsafe fn destroy(&self) { self.thread_local.free_and_invalidate(); }

    pub unsafe fn make() -> Ptr<Self> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        p
    }

    pub unsafe fn delete(instance: Ptr<Self>) {
        if !instance.is_null() {
            instance.destroy();
            rt::operator_delete(instance.cast::<rt::c_void>());
        }
    }

    pub unsafe fn archive_stack(&self, to: Ptr<i8>) -> Ptr<i8> {
        if !self.thread_local.owns_memory {
            // Force dynamic stacks prior to archiving. Any growth will do. A dynamic
            // stack is needed because stack archival & restoration rely on `memory`
            // pointing at a fixed-location backing store, whereas the static stack is
            // tied to a Stack instance.
            self.ensure_capacity(self.thread_local.memory_size.wrapping_add(1));
            rt::dcheck!(self.thread_local.owns_memory);
        }
        mem_copy(to.cast(), self.thread_local.p().cast(), Self::THREAD_LOCAL_SIZE);
        {
            let t = rt::room!(StackThreadLocal);
            t.construct(self.p());
            self.m().thread_local = t;
        }
        to.add(Self::THREAD_LOCAL_SIZE)
    }

    pub unsafe fn restore_stack(&self, from: Ptr<i8>) -> Ptr<i8> {
        mem_copy(self.thread_local.p().cast(), from.cast(), Self::THREAD_LOCAL_SIZE);
        from.add(Self::THREAD_LOCAL_SIZE)
    }
}

impl StackThreadLocal {
    pub unsafe fn reset_to_static_stack(&self, regexp_stack: Ptr<Stack>) {
        self.delete_dynamic_stack();
        self.m().memory = regexp_stack.static_stack.p().cast();
        self.m().memory_top = regexp_stack.static_stack.p().cast::<u8>().add(Stack::STATIC_STACK_SIZE);
        self.m().memory_size = Stack::STATIC_STACK_SIZE;
        self.m().stack_pointer = self.memory_top;
        self.m().limit = (regexp_stack.static_stack.p().cast::<u8>().raw() as usize)
            .wrapping_add(Stack::STACK_LIMIT_SLACK_SIZE as usize);
        self.m().owns_memory = false;
    }

    pub unsafe fn free_and_invalidate(&self) {
        self.delete_dynamic_stack();
        // This stack may not be used after being freed. Just reset to invalid values
        // to ensure we don't accidentally use old memory areas.
        self.m().memory = Ptr::null();
        self.m().memory_top = Ptr::null();
        self.m().memory_size = 0;
        self.m().stack_pointer = Ptr::null();
        self.m().limit = Stack::MEMORY_TOP;
    }

    /// Allocates and returns new memory for a dynamic stack.
    pub unsafe fn new_dynamic_stack(size: usize) -> Ptr<u8> {
        let new_memory = new_array::<u8>(size);
        new_memory
    }

    /// If a dynamic stack is used, delete its memory.
    pub unsafe fn delete_dynamic_stack(&self) {
        if self.owns_memory {
            delete_array(self.memory);
        }
    }
}

impl Stack {
    pub unsafe fn ensure_capacity(&self, mut size: usize) -> usize {
        if size > Self::MAXIMUM_STACK_SIZE {
            return NULL_ADDRESS;
        }
        if self.thread_local.memory_size < size {
            if size < Self::MINIMUM_DYNAMIC_STACK_SIZE {
                size = Self::MINIMUM_DYNAMIC_STACK_SIZE;
            }
            let new_memory = StackThreadLocal::new_dynamic_stack(size);
            if self.thread_local.memory_size > 0 {
                // Copy original memory into top of new memory.
                mem_copy(
                    new_memory.add(size).offset((self.thread_local.memory_size as isize).wrapping_neg()).cast(),
                    self.thread_local.memory.cast(),
                    self.thread_local.memory_size,
                );
                self.thread_local.delete_dynamic_stack();
            }
            let delta = self.sp_top_delta();
            self.m().thread_local.memory = new_memory;
            self.m().thread_local.memory_top = new_memory.add(size);
            self.m().thread_local.memory_size = size;
            self.m().thread_local.stack_pointer = self.thread_local.memory_top.offset(delta);
            self.m().thread_local.limit =
                (new_memory.raw() as usize).wrapping_add(Self::STACK_LIMIT_SLACK_SIZE as usize);
            self.m().thread_local.owns_memory = true;
        }
        self.thread_local.memory_top.raw() as usize
    }
}
