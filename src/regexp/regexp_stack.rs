// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-stack.cc, src/regexp/regexp-stack.h

use crate::include::v8_internal::{KB, MB, kNullAddress};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kInt32Size;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};
use crate::src::utils::memcopy::MemCopy;
use rt::offset_of;

impl StackScope {
    // Create and delete an instance to control the life-time of a growing stack.

    /// Initializes the stack memory area if necessary.
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).regexp_stack_ = Isolate::regexp_stack(isolate);
        (*this).old_sp_top_delta_ = Stack::sp_top_delta((*this).regexp_stack_);
    }

    /// Releases the stack if it has grown.
    pub unsafe fn dtor(this: *mut Self) {
        let _cmp = CmpEQImpl_isize_isize((*this).old_sp_top_delta_, Stack::sp_top_delta((*this).regexp_stack_));
        rt::check!(_cmp, V8_Fatal, c"old_sp_top_delta_ == regexp_stack_->sp_top_delta()");
        Stack::ResetIfEmpty((*this).regexp_stack_);
    }
}

impl Stack {
    /// Currently private as we need to use New/Delete instead.
    /// TODO(426514762): revert this change once its no longer needed.
    pub unsafe fn ctor(this: *mut Self) {
        (*this).static_stack_ = {
            let mut v_1: [u8; 1024] = [0; 1024];
            v_1[0] = 0;
            v_1
        };
        Stack_ThreadLocal::ctor(&raw mut (*this).thread_local_, this);
    }

    pub unsafe fn dtor(this: *mut Self) { Stack_ThreadLocal::FreeAndInvalidate(&raw mut (*this).thread_local_); }

    pub unsafe fn New() -> *mut Self {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        p_1
    }

    pub unsafe fn Delete(instance: *mut Self) {
        if !instance.is_null() {
            Self::dtor(instance);
            rt::operator_delete(instance as *mut rt::c_void);
        }
    }

    pub unsafe fn ArchiveStack(this: *mut Self, to: *mut i8) -> *mut i8 {
        if !(*this).thread_local_.owns_memory_ {
            // Force dynamic stacks prior to archiving. Any growth will do. A dynamic
            // stack is needed because stack archival & restoration rely on `memory_`
            // pointing at a fixed-location backing store, whereas the static stack is
            // tied to a Stack instance.
            Self::EnsureCapacity(this, (*this).thread_local_.memory_size_.wrapping_add(1));
        }
        MemCopy(to as *mut rt::c_void, &raw mut (*this).thread_local_ as *const rt::c_void, Self::kThreadLocalSize);
        {
            let mut t_1 = rt::room!(Stack_ThreadLocal);
            Stack_ThreadLocal::ctor(&raw mut t_1, this);
            (*this).thread_local_ = t_1;
        }
        to.add(Self::kThreadLocalSize)
    }

    pub unsafe fn RestoreStack(this: *mut Self, from: *mut i8) -> *mut i8 {
        MemCopy(&raw mut (*this).thread_local_ as *mut rt::c_void, from as *const rt::c_void, Self::kThreadLocalSize);
        from.add(Self::kThreadLocalSize)
    }
}

impl Stack_ThreadLocal {
    pub unsafe fn ResetToStaticStack(this: *mut Self, regexp_stack: *mut Stack) {
        Self::DeleteDynamicStack(this);
        (*this).memory_ = &raw mut (*regexp_stack).static_stack_ as *mut u8;
        (*this).memory_top_ = (&raw mut (*regexp_stack).static_stack_ as *mut u8).add(Stack::kStaticStackSize);
        (*this).memory_size_ = Stack::kStaticStackSize;
        (*this).stack_pointer_ = (*this).memory_top_;
        (*this).limit_ = (&raw mut (*regexp_stack).static_stack_ as *mut u8 as usize)
            .wrapping_add(Stack::kStackLimitSlackSize as usize);
        (*this).owns_memory_ = false;
    }

    pub unsafe fn FreeAndInvalidate(this: *mut Self) {
        Self::DeleteDynamicStack(this);
        // This stack may not be used after being freed. Just reset to invalid values
        // to ensure we don't accidentally use old memory areas.
        (*this).memory_ = std::ptr::null_mut::<u8>();
        (*this).memory_top_ = std::ptr::null_mut::<u8>();
        (*this).memory_size_ = 0;
        (*this).stack_pointer_ = std::ptr::null_mut::<u8>();
        (*this).limit_ = Stack::kMemoryTop;
    }

    /// Allocates and returns new memory for a dynamic stack.
    pub unsafe fn NewDynamicStack(size: usize) -> *mut u8 {
        let new_memory = NewArray::<u8>(size);
        new_memory
    }

    /// If a dynamic stack is used, delete its memory.
    pub unsafe fn DeleteDynamicStack(this: *mut Self) {
        if (*this).owns_memory_ {
            internal_DeleteArray_T_63_f1433::<u8>((*this).memory_);
        }
    }
}

impl Stack {
    pub unsafe fn EnsureCapacity(this: *mut Self, mut size: usize) -> usize {
        if size > Self::kMaximumStackSize {
            return kNullAddress;
        }
        if (*this).thread_local_.memory_size_ < size {
            if size < Self::kMinimumDynamicStackSize {
                size = Self::kMinimumDynamicStackSize;
            }
            let new_memory = Stack_ThreadLocal::NewDynamicStack(size);
            if (*this).thread_local_.memory_size_ > 0 {
                // Copy original memory into top of new memory.
                MemCopy(
                    new_memory.add(size).offset(((*this).thread_local_.memory_size_ as isize).wrapping_neg())
                        as *mut rt::c_void,
                    (*this).thread_local_.memory_ as *const rt::c_void,
                    (*this).thread_local_.memory_size_,
                );
                Stack_ThreadLocal::DeleteDynamicStack(&raw mut (*this).thread_local_);
            }
            let delta = Self::sp_top_delta(this);
            (*this).thread_local_.memory_ = new_memory;
            (*this).thread_local_.memory_top_ = new_memory.add(size);
            (*this).thread_local_.memory_size_ = size;
            (*this).thread_local_.stack_pointer_ = (*this).thread_local_.memory_top_.offset(delta);
            (*this).thread_local_.limit_ = (new_memory as usize).wrapping_add(Self::kStackLimitSlackSize as usize);
            (*this).thread_local_.owns_memory_ = true;
        }
        (*this).thread_local_.memory_top_ as usize
    }
}

/// Maintains a per-v8thread stack area that can be used by irregexp
/// implementation for its backtracking stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScope {
    pub regexp_stack_: *mut Stack,
    pub old_sp_top_delta_: isize,
}

impl rt::Destroy for StackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackScope) { StackScope::dtor(this) }
}

/// TODO(426514762): Currently this entire object is sandbox-accessible as some
/// fields of it are being written to. This is unsafe though and we'll need to
/// fix this. See the addition TODOs related to https://crbug.com/426514762.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack {
    /// TODO(426514762): this buffer is being written to from generated code.
    /// We could probably just allocate dedicated OS pages for it like we do for
    /// dynamically-sized stack buffers though (see EnsureCapacity).
    pub static_stack_: [u8; Stack::kStaticStackSize],
    pub thread_local_: Stack_ThreadLocal,
}
// It's at least double the slack size to ensure that we have a bit of
// breathing room before NativeRegExpMacroAssembler::GrowStack must be
// called.
const _: () = assert!(Stack::kStaticStackSize >= (2 * Stack::kStackLimitSlackSize) as usize);
const _: () = assert!(Stack::kStaticStackSize <= Stack::kMaximumStackSize);
const _: () = assert!(Stack::kMinimumDynamicStackSize == 2 * Stack::kStaticStackSize);

impl Stack {
    pub const kSlotSize: i32 = kInt32Size;

    /// Number of allocated locations on the stack below the limit. No sequence of
    /// pushes must be longer than this without doing a stack-limit check.
    pub const kStackLimitSlackSlotCount: i32 = 32;

    pub const kStackLimitSlackSize: i32 = Self::kStackLimitSlackSlotCount * Self::kSlotSize;

    #[inline]
    pub unsafe fn stack_pointer(this: *const Self) -> usize { (*this).thread_local_.stack_pointer_ as usize }

    #[inline]
    pub unsafe fn memory_size(this: *const Self) -> usize { (*this).thread_local_.memory_size_ }

    /// Thread local archiving.
    #[inline]
    pub unsafe fn ArchiveSpacePerThread() -> i32 { Self::kThreadLocalSize as i32 }

    #[inline]
    pub unsafe fn FreeThreadResources(this: *mut Self) {
        Stack_ThreadLocal::ResetToStaticStack(&raw mut (*this).thread_local_, this);
    }

    /// Maximal size of allocated stack area.
    pub const kMaximumStackSize: usize = (64 * MB) as usize;

    /// Artificial limit used when the thread-local state has been destroyed.
    pub const kMemoryTop: usize = usize::MAX;

    /// In addition to dynamically-allocated, variable-sized stacks, we also have
    /// a statically allocated and sized area that is used whenever no dynamic
    /// stack is allocated. This guarantees that a stack is always available and
    /// we can skip availability-checks later on.
    pub const kStaticStackSize: usize = (1 * KB) as usize;

    /// Minimal size of dynamically-allocated stack area.
    pub const kMinimumDynamicStackSize: usize = (2 * KB) as usize;
}

/// Structure holding the allocated memory, size and limit. Thread switching
/// archives and restores this struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_ThreadLocal {
    /// If memory_size_ > 0 then
    ///  - memory_, memory_top_, stack_pointer_ must be non-nullptr
    ///  - memory_top_ = memory_ + memory_size_
    ///  - memory_ <= stack_pointer_ <= memory_top_
    pub memory_: *mut u8,
    pub memory_top_: *mut u8,
    pub memory_size_: usize,
    /// TODO(426514762): this field is currently written to from generated code.
    /// Either we find a way to avoid that, or we have to move this field to
    /// it's own sandbox-accessible memory page.
    pub stack_pointer_: *mut u8,
    pub limit_: usize,
    /// Whether memory_ is owned and must be freed.
    pub owns_memory_: bool,
}

impl Stack_ThreadLocal {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, regexp_stack: *mut Stack) {
        (*this).memory_ = std::ptr::null_mut::<u8>();
        (*this).memory_top_ = std::ptr::null_mut::<u8>();
        (*this).memory_size_ = 0;
        (*this).stack_pointer_ = std::ptr::null_mut::<u8>();
        (*this).limit_ = kNullAddress;
        (*this).owns_memory_ = false;
        Self::ResetToStaticStack(this, regexp_stack);
    }

    #[inline]
    pub unsafe fn ResetToStaticStackIfEmpty(this: *mut Self, regexp_stack: *mut Stack) {
        if (*this).stack_pointer_ == (*this).memory_top_ {
            Self::ResetToStaticStack(this, regexp_stack);
        }
    }
}

impl Stack {
    pub const kThreadLocalSize: usize = size_of::<Stack_ThreadLocal>();

    /// Generated code reaches the fields of the thread-local block through
    /// these offsets from its address.
    pub const kMemoryTopOffset: i32 = offset_of!(Stack_ThreadLocal, memory_top_) as i32;

    pub const kStackPointerOffset: i32 = offset_of!(Stack_ThreadLocal, stack_pointer_) as i32;

    /// If the stack pointer gets below the limit, the code must grow the stack
    /// or report an out-of-stack exception. There is only a limited number of
    /// locations below the limit, so the code checks it during any sequence of
    /// pushes longer than that.
    pub const kLimitOffset: i32 = offset_of!(Stack_ThreadLocal, limit_) as i32;

    #[inline]
    pub unsafe fn thread_local_address(this: *mut Self) -> usize { &raw mut (*this).thread_local_ as usize }

    /// A position-independent representation of the stack pointer.
    #[inline]
    pub unsafe fn sp_top_delta(this: *const Self) -> isize {
        let result = ((*this).thread_local_.stack_pointer_ as usize as isize)
            .wrapping_sub((*this).thread_local_.memory_top_ as usize as isize);
        result
    }

    /// Resets the buffer if it has grown beyond the default/minimum size and is
    /// empty.
    #[inline]
    pub unsafe fn ResetIfEmpty(this: *mut Self) {
        Stack_ThreadLocal::ResetToStaticStackIfEmpty(&raw mut (*this).thread_local_, this);
    }
}
