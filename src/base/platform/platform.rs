// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform.cc, src/base/platform/platform.h

use std::ptr;
use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::lib::memory::Delete;
use crate::lib::string::string;
use crate::src::base::logging::{check, check_not_null, cmp_le_impl_void, v8_fatal};
use crate::src::base::platform::platform_posix::ThreadPlatformData;
use crate::src::base::platform::semaphore::Semaphore;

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
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryPermission {
    NoAccess,
    Read,
    ReadWrite,
    ReadWriteExecute,
    ReadExecute,
    /// TODO(jkummerow): Remove this when Wasm has a platform-independent
    /// w^x implementation.
    NoAccessWillJitLater,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMappedFile {
    pub vptr: *const rt::Table,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileMode {
    ReadOnly,
    ReadWrite,
}

impl MemoryMappedFile {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MemoryMappedFileVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMappedFileVtable {
    pub destroy: unsafe fn(*mut MemoryMappedFile),
    pub delete: unsafe fn(*mut MemoryMappedFile),
    pub memory: unsafe fn(*const MemoryMappedFile) -> *mut rt::c_void,
    pub size: unsafe fn(*const MemoryMappedFile) -> usize,
}

/// Support for the profiler.  Can do nothing, in which case ticks
/// occurring in shared libraries will not be properly accounted for.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLibraryAddress {
    pub library_path: string,
    pub start: usize,
    pub end: usize,
    pub aslr_slide: isize,
}

impl SharedLibraryAddress {
    #[inline]
    pub unsafe fn new(library_path: *const string, start: usize, end: usize) -> Self {
        Self { library_path: string::new_copy(library_path), start, end, aslr_slide: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSMemoryRange {
    pub start: usize,
    pub end: usize,
}

impl MemoryPermission {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::NoAccess as i32 || number > Self::NoAccessWillJitLater as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl MemoryMappedFile {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(MEMORY_MAPPED_FILE_VTABLE) } }
}

pub static MEMORY_MAPPED_FILE_VTABLE: rt::Const<(rt::VTable<MemoryMappedFileVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MemoryMappedFileVtable {
        destroy: MemoryMappedFile::destroy,
        delete: |p0| unsafe {
            MemoryMappedFile::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        memory: |p0| rt::pure_virtual(),
        size: |p0| rt::pure_virtual(),
    },
},));

impl SharedLibraryAddress {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            library_path: string::new_move(&raw mut (*other).library_path),
            start: (*other).start,
            end: (*other).end,
            aslr_slide: (*other).aslr_slide,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).library_path); }
}

rt::forward!(MemoryMappedFile as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(SharedLibraryAddress as NewWithZone<*mut SharedLibraryAddress, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(SharedLibraryAddress as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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
    pub base: *mut rt::c_void,
    pub size: usize,
}

impl AddressSpaceReservation {
    #[inline]
    pub unsafe fn base(self) -> *mut rt::c_void { self.base }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const i8) -> bool {
        OS::set_memory_region_name((*this).base, (*this).size, name)
    }

    #[inline]
    pub unsafe fn new(base: *mut rt::c_void, size: usize) -> Self { Self { base, size } }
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
pub struct Thread {
    pub vptr: *const rt::Table,
    pub data: *mut ThreadPlatformData,
    pub name: [i8; Thread::MAX_THREAD_NAME_LENGTH as usize],
    pub stack_size: i32,
    pub priority: ThreadPriority,
    pub start_semaphore: *mut Semaphore,
}

/// Priority class for the thread. Use kDefault to keep the priority
/// unchanged.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThreadPriority {
    BestEffort,
    UserVisible,
    UserBlocking,
    Default,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadOptions {
    pub name: *const i8,
    pub priority: ThreadPriority,
    pub stack_size: i32,
}

impl ThreadOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_name(c"v8:<unknown>".as_ptr(), 0) }

    #[inline]
    pub unsafe fn with_name(name: *const i8, stack_size: i32) -> Self {
        Self::with_name_and_priority(name, ThreadPriority::Default, stack_size)
    }

    #[inline]
    pub unsafe fn with_name_and_priority(name: *const i8, priority: ThreadPriority, stack_size: i32) -> Self {
        Self { name, priority, stack_size }
    }

    #[inline]
    pub unsafe fn name(self) -> *const i8 { self.name }

    #[inline]
    pub unsafe fn stack_size(self) -> i32 { self.stack_size }

    #[inline]
    pub unsafe fn priority(self) -> ThreadPriority { self.priority }
}

impl Thread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ThreadVtable)).delete)(this) }

    /// Start new thread and wait until Run() method is called on the new thread.
    #[inline]
    pub unsafe fn start_synchronously(this: *mut Self) -> bool {
        let p = rt::operator_new(size_of::<Semaphore>()) as *mut Semaphore;
        Semaphore::construct(p, 0);
        (*this).start_semaphore = p;
        if !Self::start(this) {
            return false;
        }
        Semaphore::wait((*this).start_semaphore);
        if !(*this).start_semaphore.is_null() {
            Semaphore::destroy((*this).start_semaphore);
            rt::operator_delete((*this).start_semaphore as *mut rt::c_void);
        }
        (*this).start_semaphore = ptr::null_mut();
        true
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { &raw const (*this).name as *const i8 }

    /// Abstract method for run handler.
    #[inline(always)]
    pub unsafe fn run(this: *mut Self) { ((**(this as *const *const ThreadVtable)).run)(this) }

    #[inline]
    pub unsafe fn has_thread_local(key: i32) -> bool { !Self::get_thread_local(key).is_null() }

    #[inline]
    pub unsafe fn get_existing_thread_local(key: i32) -> *mut rt::c_void { Self::get_thread_local(key) }

    /// The thread name length is limited to 16 based on Linux's implementation of
    /// prctl().
    pub const MAX_THREAD_NAME_LENGTH: i32 = 16;

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut ThreadPlatformData { (*this).data }

    #[inline]
    pub unsafe fn priority(this: *const Self) -> ThreadPriority { (*this).priority }

    #[inline]
    pub unsafe fn notify_started_and_dispatch(this: *mut Self) {
        if !(*this).start_semaphore.is_null() {
            Semaphore::signal((*this).start_semaphore);
        }
        Self::dyn_dispatch(this);
    }

    #[inline(always)]
    pub unsafe fn dyn_dispatch(this: *mut Self) { ((**(this as *const *const ThreadVtable)).dispatch)(this) }

    /// The default implementation simply calls Run().
    /// This can be overridden to perform initialization before Run() is called.
    #[inline]
    pub unsafe fn dispatch(this: *mut Self) { Self::run(this); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadVtable {
    pub destroy: unsafe fn(*mut Thread),
    pub delete: unsafe fn(*mut Thread),
    pub run: unsafe fn(*mut Thread),
    pub notify_started_and_dispatch: unsafe fn(*mut Thread),
    pub dispatch: unsafe fn(*mut Thread),
}

pub static THREAD_VTABLE: rt::Const<(rt::VTable<ThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadVtable {
        destroy: Thread::destroy,
        delete: |p0| unsafe {
            Thread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0| rt::pure_virtual(),
        notify_started_and_dispatch: Thread::notify_started_and_dispatch,
        dispatch: Thread::dispatch,
    },
},));

/// TODO(v8:10354): Make use of the stack utilities here in V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreventNonDefaultParameters {
    pub _empty: u8,
}

/// Convenience wrapper to use stack slots as unsigned values or void*
/// pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSlot {
    pub value: usize,
}

impl StackSlot {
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
pub unsafe fn eq(slot: StackSlot, other: *mut rt::c_void) -> bool {
    slot.value == StackSlot::new(ptr::null_mut()).value
}

impl Stack {
    /// Same as `get_current_stack_position()` with the difference that it uses a
    /// default parameter value and thus always returns the current frame's stack
    /// top even if this method is not inlined.
    #[inline(always)]
    pub unsafe fn get_current_frame_address(
        p1: PreventNonDefaultParameters,
        frame_address: *mut rt::c_void,
    ) -> StackSlot {
        StackSlot::new(frame_address)
    }

    /// Returns the real stack frame if slot is part of a fake frame, and slot
    /// otherwise.
    #[inline]
    pub unsafe fn get_real_stack_address_for_slot(slot: StackSlot) -> StackSlot { slot }
}

/// A pointer to current thread's stack beginning, as reported by the OS.
rt::thread_local! { pub static OS_THREAD_STACK_START: *mut rt::c_void; }

/// A pointer to current thread's stack start, as overridden by V8 or by the
/// embedder.
rt::thread_local! { pub static CUSTOM_THREAD_STACK_START: *mut rt::c_void; }

/// A pointer to current thread's reserved stack limit.
rt::thread_local! { pub static THREAD_RESERVED_STACK_LIMIT: *mut rt::c_void; }

impl Stack {
    /// Gets the lowest address that the stack can grow to.
    pub unsafe fn get_reserved_stack_limit() -> StackSlot {
        if (*THREAD_RESERVED_STACK_LIMIT.p()).is_null() {
            *THREAD_RESERVED_STACK_LIMIT.p() = Self::obtain_current_thread_stack_reserved_limit().to_void_ptr();
        }
        StackSlot::new(*THREAD_RESERVED_STACK_LIMIT.p())
    }

    /// Gets the start of the stack of the current thread.
    pub unsafe fn get_stack_start() -> StackSlot {
        if (*OS_THREAD_STACK_START.p()).is_null() {
            *OS_THREAD_STACK_START.p() = Self::obtain_current_thread_stack_start().to_void_ptr();
        }
        StackSlot::new(*OS_THREAD_STACK_START.p())
    }

    /// Gets the custom start of the stack of the current thread if set, otherwise
    /// the OS-reported stack start.
    pub unsafe fn get_effective_stack_start() -> StackSlot {
        if !(*CUSTOM_THREAD_STACK_START.p()).is_null() {
            return StackSlot::new(*CUSTOM_THREAD_STACK_START.p());
        }
        Self::get_stack_start()
    }

    /// Sets the start of the stack of the current thread and returns the previous
    /// value.
    pub unsafe fn set_current_thread_stack_start(stack_start: StackSlot) -> StackSlot {
        // DCHECK_LE(get_current_stack_position(), stack_start);
        // DCHECK_LE(stack_start, get_stack_start());
        if !eq(stack_start, ptr::null_mut()) {}
        let previous = StackSlot::new(*CUSTOM_THREAD_STACK_START.p());
        *CUSTOM_THREAD_STACK_START.p() = stack_start.to_void_ptr();
        previous
    }

    /// TODO(540324230): Remove once Blink correctly sets the stack start for
    /// all non-main threads.
    pub unsafe fn has_custom_current_thread_stack_start() -> bool { !(*CUSTOM_THREAD_STACK_START.p()).is_null() }

    /// Checks that [top, start) is a valid stack segment.
    pub unsafe fn validate_stack_segment(start: *const rt::c_void, top: *const rt::c_void, check_for_tls: bool) {
        check_not_null!(start, c"(start) != nullptr");
        check_not_null!(top, c"(top) != nullptr");
        let _cmp = cmp_le_impl_void(top, start);
        rt::check!(_cmp, v8_fatal, c"top <= start");
        let current_stack_start = Self::get_stack_start().to_void_ptr() as *const rt::c_void;
        let current_stack_top = Self::get_current_stack_position().to_void_ptr() as *const rt::c_void;
        let _cmp = cmp_le_impl_void(current_stack_top, top);
        rt::check!(_cmp, v8_fatal, c"current_stack_top <= top");
        let _cmp = cmp_le_impl_void(start, current_stack_start);
        rt::check!(_cmp, v8_fatal, c"start <= current_stack_start");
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
            let tls = OS_THREAD_STACK_START.p() as *const rt::c_void;
            check!(!(top <= tls && tls < start), c"!(top <= tls && tls < start)");
        }
    }
}

impl OS {
    pub unsafe fn get_current_thread_id() -> i32 {
        if !*GET_CURRENT_THREAD_ID_ID_GUARD.p() {
            *GET_CURRENT_THREAD_ID_ID.p() = Self::get_current_thread_id_internal();
            *GET_CURRENT_THREAD_ID_ID_GUARD.p() = true;
        }
        *GET_CURRENT_THREAD_ID_ID.p()
    }
}

rt::thread_local! { pub static GET_CURRENT_THREAD_ID_ID_GUARD: bool; }

rt::thread_local! { pub static GET_CURRENT_THREAD_ID_ID: i32; }
