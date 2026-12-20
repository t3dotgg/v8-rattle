// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform.cc, src/base/platform/platform.h

use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpLEImpl_const_void_ptr_const_void_ptr, V8_Fatal};
use crate::src::base::platform::platform_posix::Thread_PlatformData;
use crate::src::base::platform::semaphore::Semaphore;

/// A pointer to current thread's stack beginning, as reported by the OS.
rt::thread_local! { pub static os_thread_stack_start: *mut rt::c_void; }

/// A pointer to current thread's stack start, as overridden by V8 or by the
/// embedder.
rt::thread_local! { pub static custom_thread_stack_start: *mut rt::c_void; }

/// A pointer to current thread's reserved stack limit.
rt::thread_local! { pub static thread_reserved_stack_limit: *mut rt::c_void; }

impl Stack {
    /// Gets the lowest address that the stack can grow to.
    pub unsafe fn GetReservedStackLimit() -> Stack_StackSlot {
        if (*thread_reserved_stack_limit.p()).is_null() {
            *thread_reserved_stack_limit.p() = Self::ObtainCurrentThreadStackReservedLimit().to_void_ptr();
        }
        Stack_StackSlot::new(*thread_reserved_stack_limit.p())
    }

    /// Gets the start of the stack of the current thread.
    pub unsafe fn GetStackStart() -> Stack_StackSlot {
        if (*os_thread_stack_start.p()).is_null() {
            *os_thread_stack_start.p() = Self::ObtainCurrentThreadStackStart().to_void_ptr();
        }
        Stack_StackSlot::new(*os_thread_stack_start.p())
    }

    /// Gets the custom start of the stack of the current thread if set, otherwise
    /// the OS-reported stack start.
    pub unsafe fn GetEffectiveStackStart() -> Stack_StackSlot {
        if !(*custom_thread_stack_start.p()).is_null() {
            return Stack_StackSlot::new(*custom_thread_stack_start.p());
        }
        Self::GetStackStart()
    }

    /// Sets the start of the stack of the current thread and returns the previous
    /// value.
    pub unsafe fn SetCurrentThreadStackStart(stack_start: Stack_StackSlot) -> Stack_StackSlot {
        if !op_eq_mutrtcvoid(stack_start, std::ptr::null_mut::<rt::c_void>()) {}
        let previous = Stack_StackSlot::new(*custom_thread_stack_start.p());
        *custom_thread_stack_start.p() = stack_start.to_void_ptr();
        previous
    }

    /// TODO(540324230): Remove once Blink correctly sets the stack start for
    /// all non-main threads.
    pub unsafe fn HasCustomCurrentThreadStackStart() -> bool { !(*custom_thread_stack_start.p()).is_null() }

    /// Checks that [top, start) is a valid stack segment.
    pub unsafe fn ValidateStackSegment(start: *const rt::c_void, top: *const rt::c_void, check_for_tls: bool) {
        rt::check!(!start.is_null(), V8_Fatal, c"(start) != nullptr");
        rt::check!(!top.is_null(), V8_Fatal, c"(top) != nullptr");
        let _cmp = CmpLEImpl_const_void_ptr_const_void_ptr(top, start);
        rt::check!(_cmp, V8_Fatal, c"top <= start");
        let current_stack_start = Self::GetStackStart().to_void_ptr() as *const rt::c_void;
        let current_stack_top = Self::GetCurrentStackPosition().to_void_ptr() as *const rt::c_void;
        let _cmp = CmpLEImpl_const_void_ptr_const_void_ptr(current_stack_top, top);
        rt::check!(_cmp, V8_Fatal, c"current_stack_top <= top");
        let _cmp = CmpLEImpl_const_void_ptr_const_void_ptr(start, current_stack_start);
        rt::check!(_cmp, V8_Fatal, c"start <= current_stack_start");
        // TODO(540324230): Remove check_for_tls entirely and check this
        // unconditionally, once embedders correctly set the stack start for all
        // threads.
        if check_for_tls {
            // Check that the stack segment does not contain TLS data. This may be
            // violated on Linux with glibc, because pthread_create allocates a
            // single memory region for TLS data and for the stack and all threads
            // except the main thread of the process report the wrong stack start.
            //
            // If this check fails, it probably means that an embedder using V8
            // should have used v8::StackStartScope to appropriately set the stack
            // start for the current thread.
            let tls = os_thread_stack_start.p() as *const rt::c_void;
            rt::check!(!(top <= tls && tls < start), V8_Fatal, c"!(top <= tls && tls < start)");
        }
    }
}

impl OS {
    pub unsafe fn GetCurrentThreadId() -> i32 {
        if !*OS_GetCurrentThreadId_id_guard.p() {
            *OS_GetCurrentThreadId_id.p() = Self::GetCurrentThreadIdInternal();
            *OS_GetCurrentThreadId_id_guard.p() = true;
        }
        *OS_GetCurrentThreadId_id.p()
    }
}

rt::thread_local! { pub static OS_GetCurrentThreadId_id_guard: bool; }

rt::thread_local! { pub static OS_GetCurrentThreadId_id: i32; }

// ----------------------------------------------------------------------------
// OS
//
// This class has static methods for the different platform specific
// functions. Add methods here to cope with differences between the
// supported platforms.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS {
    pub _empty: u8,
}

/// Memory permissions. These should be kept in sync with the ones in
/// v8::PageAllocator and v8::PagePermissions.
pub type OS_MemoryPermission = i32;
pub mod os_memory_permission {
    pub const kNoAccess: i32 = 0;
    pub const kRead: i32 = 1;
    pub const kReadWrite: i32 = 2;
    pub const kReadWriteExecute: i32 = 3;
    pub const kReadExecute: i32 = 4;
    /// TODO(jkummerow): Remove this when Wasm has a platform-independent
    /// w^x implementation.
    pub const kNoAccessWillJitLater: i32 = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_MemoryMappedFile_vtable {
    pub destroy: unsafe fn(*mut OS_MemoryMappedFile),
    pub delete: unsafe fn(*mut OS_MemoryMappedFile),
    pub memory: unsafe fn(*const OS_MemoryMappedFile) -> *mut rt::c_void,
    pub size: unsafe fn(*const OS_MemoryMappedFile) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_MemoryMappedFile {
    pub vptr: *const rt::Table,
}

pub static OS_MemoryMappedFile_VTABLE: rt::Const<(rt::VTable<OS_MemoryMappedFile_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OS_MemoryMappedFile_vtable {
            destroy: OS_MemoryMappedFile::dtor,
            delete: |p0| unsafe {
                OS_MemoryMappedFile::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            memory: |p0| rt::pure_virtual(),
            size: |p0| rt::pure_virtual(),
        },
    },));

impl OS_MemoryMappedFile {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const OS_MemoryMappedFile_VTABLE.0.0.slots as *const rt::Table } }
}

pub type OS_MemoryMappedFile_FileMode = i32;
pub mod os_memory_mapped_file_file_mode {
    pub const kReadOnly: i32 = 0;
    pub const kReadWrite: i32 = 1;
}

impl OS_MemoryMappedFile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Support for the profiler.  Can do nothing, in which case ticks
/// occurring in shared libraries will not be properly accounted for.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_SharedLibraryAddress {
    pub library_path: basic_string<i8>,
    pub start: usize,
    pub end: usize,
    pub aslr_slide: isize,
}

impl OS_SharedLibraryAddress {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).library_path, &raw mut (*p1).library_path);
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).aslr_slide = (*p1).aslr_slide;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).library_path); }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, library_path: *const basic_string<i8>, start: usize, end: usize) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).library_path, library_path);
        (*this).start = start;
        (*this).end = end;
        (*this).aslr_slide = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_MemoryRange {
    pub start: usize,
    pub end: usize,
}

/// ----------------------------------------------------------------------------
/// AddressSpaceReservation
///
/// This class provides the same memory management functions as OS but operates
/// inside a previously reserved contiguous region of virtual address space.
///
/// Reserved address space in which no pages have been allocated is guaranteed
/// to be inaccessible and cause a fault on access. As such, creating guard
/// regions requires no further action.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressSpaceReservation {
    pub base_: *mut rt::c_void,
    pub size_: usize,
}

impl AddressSpaceReservation {
    #[inline]
    pub unsafe fn base(self) -> *mut rt::c_void { self.base_ }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size_ }

    #[inline]
    pub unsafe fn SetName(this: *mut Self, name: *const i8) -> bool {
        OS::SetMemoryRegionName((*this).base_, (*this).size_, name)
    }

    #[inline]
    pub unsafe fn new(base: *mut rt::c_void, size: usize) -> Self { Self { base_: base, size_: size } }
}

// ----------------------------------------------------------------------------
// Thread
//
// Thread objects are used for creating and running threads. When the start()
// method is called the new thread starts running the run() method in the new
// thread. The Thread object should not be deallocated before the thread has
// terminated.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Thread_vtable {
    pub destroy: unsafe fn(*mut Thread),
    pub delete: unsafe fn(*mut Thread),
    pub Run: unsafe fn(*mut Thread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut Thread),
    pub Dispatch: unsafe fn(*mut Thread),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Thread {
    pub vptr: *const rt::Table,
    pub data_: *mut Thread_PlatformData,
    pub name_: [i8; Thread::kMaxThreadNameLength as usize],
    pub stack_size_: i32,
    pub priority_: Thread_Priority,
    pub start_semaphore_: *mut Semaphore,
}

pub static Thread_VTABLE: rt::Const<(rt::VTable<Thread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Thread_vtable {
        destroy: Thread::dtor,
        delete: |p0| unsafe {
            Thread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| rt::pure_virtual(),
        NotifyStartedAndDispatch: Thread::NotifyStartedAndDispatch,
        Dispatch: Thread::Dispatch,
    },
},));

/// Priority class for the thread. Use kDefault to keep the priority
/// unchanged.
pub type Thread_Priority = i32;
pub mod thread_priority {
    pub const kBestEffort: i32 = 0;
    pub const kUserVisible: i32 = 1;
    pub const kUserBlocking: i32 = 2;
    pub const kDefault: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Thread_Options {
    pub name_: *const i8,
    pub priority_: Thread_Priority,
    pub stack_size_: i32,
}

impl Thread_Options {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_i8_ptr_i32(c"v8:<unknown>".as_ptr(), 0) }

    #[inline]
    pub unsafe fn new_i8_ptr_i32(name: *const i8, stack_size: i32) -> Self {
        Self::new_i8_ptr_Priority_i32(name, thread_priority::kDefault, stack_size)
    }

    #[inline]
    pub unsafe fn new_i8_ptr_Priority_i32(name: *const i8, priority: Thread_Priority, stack_size: i32) -> Self {
        Self { name_: name, priority_: priority, stack_size_: stack_size }
    }

    #[inline]
    pub unsafe fn name(self) -> *const i8 { self.name_ }

    #[inline]
    pub unsafe fn stack_size(self) -> i32 { self.stack_size_ }

    #[inline]
    pub unsafe fn priority(self) -> Thread_Priority { self.priority_ }
}

impl Thread {
    /// Start new thread and wait until Run() method is called on the new thread.
    #[inline]
    pub unsafe fn StartSynchronously(this: *mut Self) -> bool {
        let p_1 = rt::operator_new(size_of::<Semaphore>()) as *mut Semaphore;
        Semaphore::ctor(p_1, 0);
        (*this).start_semaphore_ = p_1;
        if !Self::Start(this) {
            return false;
        }
        Semaphore::Wait((*this).start_semaphore_);
        if !(*this).start_semaphore_.is_null() {
            Semaphore::dtor((*this).start_semaphore_);
            rt::operator_delete((*this).start_semaphore_ as *mut rt::c_void);
        }
        (*this).start_semaphore_ = std::ptr::null_mut::<Semaphore>();
        true
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { &raw const (*this).name_ as *const i8 }

    #[inline]
    pub unsafe fn HasThreadLocal(key: i32) -> bool { !Self::GetThreadLocal(key).is_null() }

    #[inline]
    pub unsafe fn GetExistingThreadLocal(key: i32) -> *mut rt::c_void { Self::GetThreadLocal(key) }

    /// The thread name length is limited to 16 based on Linux's implementation of
    /// prctl().
    pub const kMaxThreadNameLength: i32 = 16;

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Thread_PlatformData { (*this).data_ }

    #[inline]
    pub unsafe fn priority(this: *const Self) -> Thread_Priority { (*this).priority_ }

    #[inline]
    pub unsafe fn NotifyStartedAndDispatch(this: *mut Self) {
        if !(*this).start_semaphore_.is_null() {
            Semaphore::Signal((*this).start_semaphore_);
        }
        ((**(this as *const *const Thread_vtable)).Dispatch)(this);
    }

    /// The default implementation simply calls Run().
    /// This can be overridden to perform initialization before Run() is called.
    #[inline]
    pub unsafe fn Dispatch(this: *mut Self) { ((**(this as *const *const Thread_vtable)).Run)(this); }
}

/// TODO(v8:10354): Make use of the stack utilities here in V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_PreventNonDefaultParameters {
    pub _empty: u8,
}

/// Convenience wrapper to use stack slots as unsigned values or void*
/// pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_StackSlot {
    pub value: usize,
}

impl Stack_StackSlot {
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new(value: *mut rt::c_void) -> Self { Self { value: value as usize } }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_void_ptr(self) -> *mut rt::c_void { self.value as *mut rt::c_void }

    /// NOLINT
    #[inline]
    pub unsafe fn to_usize(self) -> usize { self.value }
}

#[inline]
pub unsafe fn op_eq_mutrtcvoid(slot: Stack_StackSlot, other: *mut rt::c_void) -> bool {
    slot.value == Stack_StackSlot::new(std::ptr::null_mut::<rt::c_void>()).value
}

impl Stack {
    /// Same as `GetCurrentStackPosition()` with the difference that it uses a
    /// default parameter value and thus always returns the current frame's stack
    /// top even if this method is not inlined.
    #[inline(always)]
    pub unsafe fn GetCurrentFrameAddress(
        p1: Stack_PreventNonDefaultParameters,
        frame_address: *mut rt::c_void,
    ) -> Stack_StackSlot {
        Stack_StackSlot::new(frame_address)
    }

    /// Returns the real stack frame if slot is part of a fake frame, and slot
    /// otherwise.
    #[inline]
    pub unsafe fn GetRealStackAddressForSlot(slot: Stack_StackSlot) -> Stack_StackSlot { slot }
}
