// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-posix.cc, src/base/platform/platform-posix.h

use crate::builtin::__va_list_tag;
use crate::imports::{
    __errno_location, __libc_stack_end, _exit, abort, close, dlsym, fclose, ferror, fflush, fileno, fopen, fseek,
    ftell, ftruncate, fwrite, getpid, getrusage, localtime_r, madvise, mkstemp, mmap, mprotect, munmap, prctl_dba91,
    prctl_f3d52, pthread_attr_destroy, pthread_attr_getstack, pthread_attr_init, pthread_attr_setstacksize,
    pthread_getattr_np, pthread_getspecific, pthread_join, pthread_key_create, pthread_key_delete, pthread_self,
    pthread_setspecific, remove, setpriority, sigaltstack, stderr, stdout, strerror, strncpy, syscall_c14d0, sysconf,
    tmpfile, unlink, usleep, vfprintf,
};
use crate::include::v8_platform::SharedMemoryHandle;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_attr_t;
use crate::lib::x86_64_linux_gnu::bits::resource::{PRIO_PROCESS, RUSAGE_SELF};
use crate::lib::x86_64_linux_gnu::bits::ss_flags::SS_DISABLE;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio::vprintf;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::stack_t::stack_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::src::base::abort_mode::{abort_mode, g_abort_mode};
use crate::src::base::lazy_instance::{LazyMutex, LeakyObject};
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_void_ptr_void_ptr, CmpGEImpl_usize_i32, CmpNEImpl_void_ptr_mutrtcvoid, V8_Fatal,
    base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::macros::{AlignedAddress_void, RoundUp_usize, Use};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{
    AddressSpaceReservation, OS, OS_MemoryMappedFile, OS_MemoryMappedFile_FileMode, OS_MemoryPermission, Stack,
    Stack_PreventNonDefaultParameters, Stack_StackSlot, Thread, Thread_Options, Thread_VTABLE,
    os_memory_mapped_file_file_mode, os_memory_permission, thread_priority,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::{Time, TimeDelta};
use crate::src::base::timezone_cache::{TimezoneCache, TimezoneCache_TimeZoneDetection};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;

pub const kNoThread: usize = 0;

pub static g_gc_fake_mmap: rt::Global<*const i8> = rt::Global::new(std::ptr::null::<i8>());

pub static GetPlatformRandomNumberGenerator_object: rt::Global<LeakyObject<RandomNumberGenerator, 24>> =
    rt::Global::zeroed();

pub static GetPlatformRandomNumberGenerator_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetPlatformRandomNumberGenerator() -> *mut RandomNumberGenerator {
    if GetPlatformRandomNumberGenerator_object_guard.begin() {
        LeakyObject::<RandomNumberGenerator, 24>::base_ctor_233_024fa(GetPlatformRandomNumberGenerator_object.p());
        GetPlatformRandomNumberGenerator_object_guard.end();
    }
    LeakyObject::<RandomNumberGenerator, 24>::base_get_79fc9(GetPlatformRandomNumberGenerator_object.p())
}

pub static rng_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub const kMmapFdOffset: i32 = 0;

pub type PageType = i32;
pub mod page_type {
    pub const kShared: i32 = 0;
    pub const kPrivate: i32 = 1;
}

pub unsafe fn GetFlagsForMemoryPermission(
    access: OS_MemoryPermission,
    page_type: PageType,
    handle: __Cr_optional_15d95<SharedMemoryHandle>,
    fixed: bool,
) -> i32 {
    let mut flags: i32 = 0;
    if !handle.base.base.base.base.base.__Cr_has_value_const_bef97() {
        flags |= 0x20;
    }
    if fixed {
        flags |= 0x10;
    }
    flags |= if page_type == page_type::kShared { 1 } else { 2 };
    if access == os_memory_permission::kNoAccess || access == os_memory_permission::kNoAccessWillJitLater {
        flags |= 0x04000;
    }
    flags
}

pub unsafe fn Allocate(
    hint: *mut rt::c_void,
    size: usize,
    access: OS_MemoryPermission,
    page_type: PageType,
    mut handle: __Cr_optional_15d95<SharedMemoryHandle>,
    fixed: bool,
) -> *mut rt::c_void {
    let prot = GetProtectionFromMemoryPermission(access);
    let flags = GetFlagsForMemoryPermission(access, page_type, handle, fixed);
    let fd: i32 = if handle.base.base.base.base.base.__Cr_has_value_const_bef97() {
        (*__Cr_optional_15d95::<SharedMemoryHandle>::__Cr_op_arrow_020a9(&raw mut handle)).GetPlatformHandle()
    } else {
        -1
    };
    let result = mmap(hint, size, prot, flags, fd, kMmapFdOffset as isize);
    if result == usize::MAX as *mut rt::c_void {
        return std::ptr::null_mut::<rt::c_void>();
    }
    result
}

/// TODO(v8:10026): Add the right permission flag to make executable pages
/// guarded.
pub unsafe fn GetProtectionFromMemoryPermission(access: OS_MemoryPermission) -> i32 {
    match access {
        os_memory_permission::kNoAccess | os_memory_permission::kNoAccessWillJitLater => return 0,
        os_memory_permission::kRead => return 1,
        os_memory_permission::kReadWrite => return 1 | 2,
        os_memory_permission::kReadWriteExecute => return 1 | 2 | 4,
        os_memory_permission::kReadExecute => return 1 | 4,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn PosixInitializeCommon(gc_fake_mmap: *const i8) { *g_gc_fake_mmap.p() = gc_fake_mmap; }

impl OS {
    /// Initialize the OS class.
    /// - gc_fake_mmap: Name of the file for fake gc mmap used in ll_prof.
    pub unsafe fn Initialize(gc_fake_mmap: *const i8) { PosixInitializeCommon(gc_fake_mmap); }

    /// Check whether CET shadow stack is enabled.
    pub unsafe fn IsHardwareEnforcedShadowStacksEnabled() -> bool { false }

    /// Ensure that an alternative stack is available for signal handlers on the
    /// current thread on platforms that support this. If necessary, this function
    /// will allocate memory for an alternative stack and register it with the OS.
    pub unsafe fn EnsureAlternativeSignalStackIsAvailableForCurrentThread() {
        // sigaltstack() is forbidden on tvOS and its usage causes build errors.

        let mut ss = rt::room!(stack_t);
        let mut old_ss = rt::room!(stack_t);
        rt::memset_inline(&raw mut ss as *mut rt::c_void, 0i32, size_of::<stack_t>());
        rt::memset_inline(&raw mut old_ss as *mut rt::c_void, 0i32, size_of::<stack_t>());
        if sigaltstack(std::ptr::null::<stack_t>(), &raw mut old_ss) == -1 {
            V8_Fatal(
                c"sigaltstack failed with error %d: %s".as_ptr(),
                rt::va!(*__errno_location(), strerror(*__errno_location())),
            );
        }
        // If an alternative stack is already registered, there's nothing left to do.
        if (old_ss.ss_flags & SS_DISABLE as i32) == 0 {
            return;
        }
        // The default alternative stack size of SIGSTKSZ can be too small (e.g.
        // 8192). For example the profiler signal handler requires a larger stack.
        let kStackSize = (1024i32 * 1024) as usize;
        let _cmp = CmpGEImpl_usize_i32(kStackSize, 8192);
        rt::check!(_cmp, V8_Fatal, c"kStackSize >= 8192");
        // Allocate the alternative stack with guard regions on both sides to
        // ensure that we catch stack overflows (and similar issues) on that stack.
        let kPageSize = Self::AllocatePageSize();
        let kAllocationSize = kStackSize.wrapping_add(2usize.wrapping_mul(kPageSize));
        let ptr = Self::Allocate(
            std::ptr::null_mut::<rt::c_void>(),
            kAllocationSize,
            kPageSize,
            os_memory_permission::kNoAccess,
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let _cmp = CmpNEImpl_void_ptr_mutrtcvoid(ptr, std::ptr::null_mut::<rt::c_void>());
        rt::check!(_cmp, V8_Fatal, c"ptr != nullptr");
        let stack_ptr = (ptr as *mut i8).add(kPageSize) as *mut rt::c_void;
        rt::check!(
            Self::SetPermissions(stack_ptr, kStackSize, os_memory_permission::kReadWrite),
            V8_Fatal,
            c"SetPermissions(stack_ptr, kStackSize, MemoryPermission::kReadWrite)"
        );
        ss.ss_sp = stack_ptr;
        ss.ss_size = kStackSize;
        ss.ss_flags = 0;
        if sigaltstack(&raw const ss, std::ptr::null_mut::<stack_t>()) == -1 {
            V8_Fatal(
                c"sigaltstack failed with error %d: %s".as_ptr(),
                rt::va!(*__errno_location(), strerror(*__errno_location())),
            );
        }
    }

    /// Returns the activation frame alignment constraint or zero if
    /// the platform doesn't care. Guaranteed to be a power of two.
    pub unsafe fn ActivationFrameAlignment() -> i32 {
        // Otherwise we just assume 16 byte alignment, i.e.:
        // - With gcc 4.4 the tree vectorization optimizer can generate code
        //   that requires 16 byte alignment such as movdqa on x86.
        // - Mac OS X, PPC and Solaris (64-bit) activation frames must
        //   be 16 byte-aligned;  see "Mac OS X ABI Function Call Guide"
        16
    }

    pub unsafe fn AllocatePageSize() -> usize {
        if OS_AllocatePageSize_page_size_guard.begin() {
            *OS_AllocatePageSize_page_size.p() = sysconf(_SC_PAGESIZE as i32) as usize;
            OS_AllocatePageSize_page_size_guard.end();
        }
        *OS_AllocatePageSize_page_size.p()
    }
}

pub static OS_AllocatePageSize_page_size: rt::Global<usize> = rt::Global::zeroed();

pub static OS_AllocatePageSize_page_size_guard: rt::StaticGuard = rt::StaticGuard::new();

impl OS {
    pub unsafe fn CommitPageSize() -> usize {
        // Commit and allocate page size are the same on posix.
        Self::AllocatePageSize()
    }

    pub unsafe fn SetRandomMmapSeed(seed: isize) {
        if seed != 0 {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(rng_mutex.p())));
            RandomNumberGenerator::SetSeed(GetPlatformRandomNumberGenerator(), seed);
        }
    }

    pub unsafe fn GetRandomMmapAddr() -> *mut rt::c_void {
        let mut raw_addr: usize = 0;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(rng_mutex.p())));
            RandomNumberGenerator::NextBytes(
                GetPlatformRandomNumberGenerator(),
                &raw mut raw_addr as *mut rt::c_void,
                size_of::<usize>(),
            );
        }
        // Currently available CPUs have 48 bits of virtual addressing.  Truncate
        // the hint address to 46 bits to give the kernel a fighting chance of
        // fulfilling our placement request.
        raw_addr &= 0x3FFFFFFFF000;
        raw_addr as *mut rt::c_void
    }

    // TODO(bbudge) Move Cygwin and Fuchsia stuff into platform-specific files.

    pub unsafe fn Allocate(
        mut hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: OS_MemoryPermission,
        handle: __Cr_optional_15d95<SharedMemoryHandle>,
    ) -> *mut rt::c_void {
        let page_size = Self::AllocatePageSize();
        hint = AlignedAddress_void(hint, alignment);
        // Add the maximum misalignment so we are guaranteed an aligned base address.
        let mut request_size = size.wrapping_add(alignment.wrapping_sub(page_size));
        request_size = RoundUp_usize(request_size, Self::AllocatePageSize() as isize);
        let page_type = page_type::kPrivate;
        let result = Allocate(hint, request_size, access, page_type, handle, false);
        if result.is_null() {
            return std::ptr::null_mut::<rt::c_void>();
        }
        // Unmap memory allocated before the aligned base address.
        let base = result as *mut u8;
        let aligned_base = RoundUp_usize(base as usize, alignment as isize) as *mut u8;
        if aligned_base != base {
            let prefix_size = rt::ptr_diff(aligned_base, base) as usize;
            Self::Free(base as *mut rt::c_void, prefix_size);
            request_size = request_size.wrapping_sub(prefix_size);
        }
        // Unmap memory allocated after the potentially unaligned end.
        if size != request_size {
            let suffix_size = request_size.wrapping_sub(size);
            Self::Free(aligned_base.add(size) as *mut rt::c_void, suffix_size);
            request_size = request_size.wrapping_sub(suffix_size);
        }
        if aligned_base != base && handle.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // We have to remap because the base of mapping must correspond to the base
            // of the underlying file.
            // fixed
            let new_base = Allocate(aligned_base as *mut rt::c_void, size, access, page_type, handle, true) as *mut u8;
            if new_base != aligned_base {
                return std::ptr::null_mut::<rt::c_void>();
            }
        }
        aligned_base as *mut rt::c_void
    }

    pub unsafe fn AllocateShared(size: usize, access: OS_MemoryPermission) -> *mut rt::c_void {
        Allocate(
            std::ptr::null_mut::<rt::c_void>(),
            size,
            access,
            page_type::kShared,
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
            false,
        )
    }

    pub unsafe fn Free(address: *mut rt::c_void, size: usize) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, munmap(address, size));
        rt::check!(_cmp, V8_Fatal, c"0 == munmap(address, size)");
    }

    // Darwin specific implementation in platform-darwin.cc.

    pub unsafe fn AllocateShared_void_ptr(
        hint: *mut rt::c_void,
        size: usize,
        access: OS_MemoryPermission,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> *mut rt::c_void {
        let prot = GetProtectionFromMemoryPermission(access);
        let fd = handle.GetPlatformHandle();
        let result = mmap(hint, size, prot, 1, fd, offset as isize);
        if result == usize::MAX as *mut rt::c_void {
            return std::ptr::null_mut::<rt::c_void>();
        }
        result
    }

    pub unsafe fn FreeShared(address: *mut rt::c_void, size: usize) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, munmap(address, size));
        rt::check!(_cmp, V8_Fatal, c"0 == munmap(address, size)");
    }

    pub unsafe fn Release(address: *mut rt::c_void, size: usize) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, munmap(address, size));
        rt::check!(_cmp, V8_Fatal, c"0 == munmap(address, size)");
    }

    pub unsafe fn SetPermissions(address: *mut rt::c_void, size: usize, access: OS_MemoryPermission) -> bool {
        let prot = GetProtectionFromMemoryPermission(access);
        let ret_ = mprotect(address, size, prot);
        // Setting permissions can fail if the limit of VMAs is exceeded.
        // Any failure that's not OOM likely indicates a bug in the caller (e.g.
        // using an invalid mapping) so attempt to catch that here to facilitate
        // debugging of these failures.
        if ret_ != 0 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(12, *__errno_location());
            rt::check!(_cmp, V8_Fatal, c"12 == (*__errno_location ())");
        }
        if ret_ == 0 && access == os_memory_permission::kNoAccess {
            // This is advisory; ignore errors and continue execution.
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<bool>(&mut Self::DiscardSystemPages(address, size))];
        }
        ret_ == 0
    }

    /// Make part of the process's data memory read-only.
    pub unsafe fn SetDataReadOnly(address: *mut rt::c_void, size: usize) {
        let _cmp = CmpEQImpl_i32_usize(0, rt::rem(address as usize, Self::CommitPageSize()));
        rt::check!(_cmp, V8_Fatal, c"0 == reinterpret_cast<uintptr_t>(address) % CommitPageSize()");
        let _cmp = CmpEQImpl_i32_usize(0, rt::rem(size, Self::CommitPageSize()));
        rt::check!(_cmp, V8_Fatal, c"0 == size % CommitPageSize()");
        if mprotect(address, size, 1) != 0 {
            V8_Fatal(
                c"Failed to protect data memory at %p +%zu; error %d\n".as_ptr(),
                rt::va!(address, size, *__errno_location()),
            );
        }
    }

    /// Assign a name to a memory region.
    ///
    /// For example on Linux, if the kernel supports this, the name will
    /// afterwards show up in /proc/$pid/maps.
    pub unsafe fn SetMemoryRegionName(address: *const rt::c_void, size: usize, name: *const i8) -> bool {
        prctl_f3d52(0x53564d41, 0, address, size, name) == 0
    }

    pub unsafe fn RecommitPages(address: *mut rt::c_void, size: usize, access: OS_MemoryPermission) -> bool { true }

    pub unsafe fn DiscardSystemPages(address: *mut rt::c_void, size: usize) -> bool {
        // Roughly based on PartitionAlloc's DiscardSystemPagesInternal
        // (base/allocator/partition_allocator/page_allocator_internals_posix.h)
        let ret_ = madvise(address, size, 4);
        // madvise with MADV_DONTNEED only fails on illegal parameters. That's a bug
        // in the caller.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, ret_);
        rt::check!(_cmp, V8_Fatal, c"0 == ret");
        true
    }

    /// See AIX version for details.
    /// static
    pub unsafe fn DecommitPages(address: *mut rt::c_void, size: usize) -> bool {
        // From https://pubs.opengroup.org/onlinepubs/9699919799/functions/mmap.html:
        // "If a MAP_FIXED request is successful, then any previous mappings [...] for
        // those whole pages containing any part of the address range [pa,pa+len)
        // shall be removed, as if by an appropriate call to munmap(), before the new
        // mapping is established." As a consequence, the memory will be
        // zero-initialized on next access.
        let ret_ = mmap(address, size, 0, 0x10 | 0x20 | 2, -1, 0);
        if ret_ == usize::MAX as *mut rt::c_void {
            // Decommitting pages can fail if the limit of VMAs is exceeded.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(12, *__errno_location());
            rt::check!(_cmp, V8_Fatal, c"12 == (*__errno_location ())");
            return false;
        }
        let _cmp = CmpEQImpl_void_ptr_void_ptr(ret_, address);
        rt::check!(_cmp, V8_Fatal, c"ret == address");
        true
    }

    pub unsafe fn SealPages(address: *mut rt::c_void, size: usize) -> bool { false }

    pub unsafe fn CanReserveAddressSpace() -> bool { true }

    pub unsafe fn CreateAddressSpaceReservation(
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        max_permission: OS_MemoryPermission,
        handle: __Cr_optional_15d95<SharedMemoryHandle>,
    ) -> __Cr_optional_15d95<AddressSpaceReservation> {
        // On POSIX, address space reservations are backed by private memory mappings.
        let mut permission = os_memory_permission::kNoAccess;
        if max_permission == os_memory_permission::kReadWriteExecute {
            permission = os_memory_permission::kNoAccessWillJitLater;
        }
        let mut reservation = Self::Allocate(hint, size, alignment, permission, handle);
        if reservation.is_null() && permission == os_memory_permission::kNoAccessWillJitLater {
            // Retry without MAP_JIT, for example in case we are running on an old OS X.
            permission = os_memory_permission::kNoAccess;
            reservation = Self::Allocate(hint, size, alignment, permission, handle);
        }
        if reservation.is_null() {
            return __Cr_optional_15d95::<AddressSpaceReservation>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<AddressSpaceReservation>::__Cr_new_T_389_124fd(AddressSpaceReservation::new(
            reservation,
            size,
        ))
    }

    pub unsafe fn FreeAddressSpaceReservation(reservation: AddressSpaceReservation) {
        Self::Free(reservation.base(), reservation.size());
    }

    // Darwin specific implementation in platform-darwin.cc.

    /// Helpers to create shared memory objects. Currently only used for testing.
    /// static
    /// Need to disable CFI_ICALL due to the indirect call to memfd_create.
    pub unsafe fn CreateSharedMemoryHandleForTesting(size: usize) -> __Cr_optional_15d95<SharedMemoryHandle> {
        // Use memfd_create if available, otherwise mkstemp.
        let memfd_create: Option<unsafe fn(*const i8, u32) -> i32> =
            rt::fn_from_address(dlsym(std::ptr::null_mut::<rt::c_void>(), c"memfd_create".as_ptr()) as usize);
        let mut fd: i32 = -1;
        if memfd_create.is_some() {
            fd = rt::known(memfd_create)(c"V8MemFDForTesting".as_ptr(), 0);
        }
        if fd == -1 {
            let mut filename: [i8; 36] = const { rt::chars(b"/tmp/v8_tmp_file_for_testing_XXXXXX") };
            fd = mkstemp(&raw mut filename as *mut i8);
            if fd != -1 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, unlink(&raw mut filename as *const i8));
                rt::check!(_cmp, V8_Fatal, c"0 == unlink(filename)");
            }
        }
        if fd == -1 {
            return __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, ftruncate(fd, size as isize));
        rt::check!(_cmp, V8_Fatal, c"0 == ftruncate(fd, size)");
        __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_T_389_124fd(SharedMemoryHandle::FromPlatformHandle(fd))
    }

    pub unsafe fn DestroySharedMemoryHandle(handle: SharedMemoryHandle) {
        let fd = handle.GetPlatformHandle();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, close(fd));
        rt::check!(_cmp, V8_Fatal, c"0 == close(fd)");
    }

    pub unsafe fn HasLazyCommits() -> bool { true }

    pub unsafe fn GetGCFakeMMapFile() -> *const i8 { *g_gc_fake_mmap.p() }

    /// Sleep for a specified time interval.
    pub unsafe fn Sleep(interval: TimeDelta) { usleep(TimeDelta::InMicroseconds(&raw const interval) as u32); }

    /// Abort the current process.
    pub unsafe fn Abort() -> ! {
        match *g_abort_mode.p() {
            abort_mode::kExitWithSuccessAndIgnoreDcheckFailures => {
                _exit(0);
            }
            abort_mode::kExitWithFailureAndIgnoreDcheckFailures => {
                _exit(-1);
            }
            abort_mode::kImmediateCrash => {
                OS_Abort_Lambda::call(&OS_Abort_Lambda { _empty: 0 });
                rt::unreachable();
            }
            abort_mode::kExitIfNoSecurityImpact | abort_mode::kDefault => {}
            _ => {}
        }
        // Redirect to std abort to signal abnormal program termination.
        abort()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_Abort_Lambda {
    pub _empty: u8,
}

impl OS_Abort_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

impl OS {
    /// Debug break.
    pub unsafe fn DebugBreak() { rt::debug_break(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixMemoryMappedFile {
    pub base: OS_MemoryMappedFile,
    pub file_: *mut _IO_FILE,
    pub memory_: *mut rt::c_void,
    pub size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixMemoryMappedFile_vtable {
    pub destroy: unsafe fn(*mut PosixMemoryMappedFile),
    pub delete: unsafe fn(*mut PosixMemoryMappedFile),
    pub memory: unsafe fn(*const PosixMemoryMappedFile) -> *mut rt::c_void,
    pub size: unsafe fn(*const PosixMemoryMappedFile) -> usize,
}

pub static PosixMemoryMappedFile_VTABLE: rt::Const<(rt::VTable<PosixMemoryMappedFile_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PosixMemoryMappedFile_vtable {
            destroy: PosixMemoryMappedFile::dtor,
            delete: |p0| unsafe {
                PosixMemoryMappedFile::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            memory: PosixMemoryMappedFile::memory,
            size: PosixMemoryMappedFile::size,
        },
    },));

impl PosixMemoryMappedFile {
    #[inline]
    pub unsafe fn new(file: *mut _IO_FILE, memory: *mut rt::c_void, size: usize) -> Self {
        let mut this = Self { base: OS_MemoryMappedFile::new(), file_: file, memory_: memory, size_: size };
        this.base.vptr = &raw const PosixMemoryMappedFile_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn memory(this: *const Self) -> *mut rt::c_void { (*this).memory_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl OS_MemoryMappedFile {
    pub unsafe fn open(name: *const i8, mode: OS_MemoryMappedFile_FileMode) -> *mut Self {
        let fopen_mode: *const i8 =
            if mode == os_memory_mapped_file_file_mode::kReadOnly { c"r".as_ptr() } else { c"r+".as_ptr() };
        rt::local!(statbuf, stat);
        // Make sure path exists and is not a directory.
        if crate::lib::x86_64_linux_gnu::sys::stat::stat(name, statbuf) == 0
            && ((*statbuf).st_mode & 0o170000) != 0o040000
        {
            let file = fopen(name, fopen_mode);
            if !file.is_null() {
                if fseek(file, 0, 2) == 0 {
                    let size = ftell(file); // NOLINT(runtime/int)
                    if size == 0 {
                        return rt::new_at(
                            rt::operator_new(size_of::<PosixMemoryMappedFile>()) as *mut PosixMemoryMappedFile,
                            PosixMemoryMappedFile::new(file, std::ptr::null_mut::<rt::c_void>(), 0),
                        ) as *mut Self;
                    }
                    if size > 0 {
                        let mut prot: i32 = 1;
                        let mut flags: i32 = 2;
                        if mode == os_memory_mapped_file_file_mode::kReadWrite {
                            prot |= 2;
                            flags = 1;
                        }
                        let memory = mmap(OS::GetRandomMmapAddr(), size as usize, prot, flags, fileno(file), 0);
                        if memory != usize::MAX as *mut rt::c_void {
                            return rt::new_at(
                                rt::operator_new(size_of::<PosixMemoryMappedFile>()) as *mut PosixMemoryMappedFile,
                                PosixMemoryMappedFile::new(file, memory, size as usize),
                            ) as *mut Self;
                        }
                    }
                }
                fclose(file);
            }
        }
        std::ptr::null_mut::<Self>()
    }

    pub unsafe fn create(name: *const i8, size: usize, initial: *mut rt::c_void) -> *mut Self {
        let file = fopen(name, c"w+".as_ptr());
        if !file.is_null() {
            if size == 0 {
                return rt::new_at(
                    rt::operator_new(size_of::<PosixMemoryMappedFile>()) as *mut PosixMemoryMappedFile,
                    PosixMemoryMappedFile::new(file, std::ptr::null_mut::<rt::c_void>(), 0),
                ) as *mut Self;
            }
            let result = fwrite(initial, 1, size, file);
            if result == size && ferror(file) == 0 {
                let memory = mmap(OS::GetRandomMmapAddr(), result, 1 | 2, 1, fileno(file), 0);
                if memory != usize::MAX as *mut rt::c_void {
                    return rt::new_at(
                        rt::operator_new(size_of::<PosixMemoryMappedFile>()) as *mut PosixMemoryMappedFile,
                        PosixMemoryMappedFile::new(file, memory, result),
                    ) as *mut Self;
                }
            }
            fclose(file);
        }
        std::ptr::null_mut::<Self>()
    }
}

impl PosixMemoryMappedFile {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).memory_.is_null() {
            OS::Free((*this).memory_, RoundUp_usize((*this).size_, OS::AllocatePageSize() as isize));
        }
        fclose((*this).file_);
        OS_MemoryMappedFile::dtor(this as *mut OS_MemoryMappedFile);
    }
}

impl OS {
    pub unsafe fn GetCurrentProcessId() -> i32 { getpid() }

    pub unsafe fn GetCurrentThreadIdInternal() -> i32 { syscall_c14d0(186) as i32 }

    pub unsafe fn ExitProcess(exit_code: i32) -> ! {
        // Use _exit instead of exit to avoid races between isolate
        // threads and static destructors.
        fflush(*stdout.p());
        fflush(*stderr.p());
        _exit(exit_code)
    }

    // ----------------------------------------------------------------------------
    // POSIX date/time support.
    //

    /// Returns the accumulated user time for thread. This routine
    /// can be used for profiling. The implementation should
    /// strive for high-precision timer resolution, preferable
    /// micro-second resolution.
    pub unsafe fn GetUserTime(secs: *mut u32, usecs: *mut u32) -> i32 {
        rt::local!(usage, rusage);
        if getrusage(RUSAGE_SELF, usage) < 0 {
            return -1;
        }
        *secs = (*usage).ru_utime.tv_sec as u32;
        *usecs = (*usage).ru_utime.tv_usec as u32;
        0
    }

    /// Obtain the peak memory usage in kilobytes
    pub unsafe fn GetPeakMemoryUsageKb() -> i32 {
        rt::local!(usage, rusage);
        if getrusage(RUSAGE_SELF, usage) < 0 {
            return -1;
        }
        // Most other cases (at least Linux, IOS, return kilobytes)
        (*usage).ru_maxrss as i32
    }

    /// Returns current time as the number of milliseconds since
    /// 00:00:00 UTC, January 1, 1970.
    pub unsafe fn TimeCurrentMillis() -> f64 { Time::ToJsTime(&Time::Now()) }
}

impl PosixTimezoneCache {
    pub unsafe fn DaylightSavingsOffset(this: *mut Self, time: f64) -> f64 {
        if isnan_f64(time) {
            return f64::NAN;
        }
        let tv: isize = rt::f64_to_isize(rt::math::floor(time / Self::msPerSecond as f64));
        let mut tm = rt::room!(tm);
        let t = localtime_r(&raw const tv, &raw mut tm);
        if t.is_null() {
            return f64::NAN;
        }
        (if (*t).tm_isdst > 0 { 3600 * Self::msPerSecond } else { 0i32 }) as f64
    }
}

impl OS {
    /// Returns last OS error.
    pub unsafe fn GetLastError() -> i32 { *__errno_location() }

    // ----------------------------------------------------------------------------
    // POSIX stdio support.
    //

    pub unsafe fn FOpen(path: *const i8, mode: *const i8) -> *mut _IO_FILE {
        let file = fopen(path, mode);
        if file.is_null() {
            return std::ptr::null_mut::<_IO_FILE>();
        }
        rt::local!(file_stat, stat);
        if fstat(fileno(file), file_stat) != 0 {
            fclose(file);
            return std::ptr::null_mut::<_IO_FILE>();
        }
        let is_regular_file = ((*file_stat).st_mode & 0o100000) != 0;
        if is_regular_file {
            return file;
        }
        fclose(file);
        std::ptr::null_mut::<_IO_FILE>()
    }

    pub unsafe fn Remove(path: *const i8) -> bool { remove(path) == 0 }

    pub unsafe fn DirectorySeparator() -> i8 { b'/' as i8 }

    pub unsafe fn isDirectorySeparator(ch: i8) -> bool { ch == Self::DirectorySeparator() }

    /// Opens a temporary file, the file is auto removed on close.
    pub unsafe fn OpenTemporaryFile() -> *mut _IO_FILE { tmpfile() }
}

pub static OS_LogFileOpenMode: rt::Const<*const i8> = rt::Const::new(c"w+".as_ptr());

impl OS {
    /// Print output to console. This is mostly used for debugging output.
    /// On platforms that has standard terminal output, the output
    /// should go to stdout.
    pub unsafe fn Print(format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        Self::VPrint(format, &raw mut args as *mut __va_list_tag);
    }

    pub unsafe fn VPrint(format: *const i8, args: *mut __va_list_tag) { vprintf(format, args); }

    /// Print output to a file. This is mostly used for debugging output.
    pub unsafe fn FPrint(out: *mut _IO_FILE, format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        Self::VFPrint(out, format, &raw mut args as *mut __va_list_tag);
    }

    pub unsafe fn VFPrint(out: *mut _IO_FILE, format: *const i8, args: *mut __va_list_tag) {
        vfprintf(out, format, args);
    }

    /// Print error output to console. This is mostly used for error message
    /// output. On platforms that has standard terminal output, the output
    /// should go to stderr.
    pub unsafe fn PrintError(format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        Self::VPrintError(format, &raw mut args as *mut __va_list_tag);
        fflush(*stderr.p());
    }

    pub unsafe fn VPrintError(format: *const i8, args: *mut __va_list_tag) { vfprintf(*stderr.p(), format, args); }

    /// Safe formatting print. Ensures that str is always null-terminated.
    /// Returns the number of chars written, or -1 if output was truncated.
    pub unsafe fn SNPrintF(str_: *mut i8, length: usize, format: *const i8, va_: rt::Varargs) -> i32 {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let result = Self::VSNPrintF(str_, length, format, &raw mut args as *mut __va_list_tag);
        result
    }

    pub unsafe fn VSNPrintF(str_: *mut i8, length: usize, format: *const i8, args: *mut __va_list_tag) -> i32 {
        let n = vsnprintf(str_, length, format, args);
        if n < 0 || n as usize >= length {
            // If the length is zero, the assignment fails.
            if length > 0 {
                *str_.add(length.wrapping_sub(1)) = 0;
            }
            -1
        } else {
            n
        }
    }

    // ----------------------------------------------------------------------------
    // POSIX string support.
    //

    pub unsafe fn StrNCpy(dest: *mut i8, length: usize, src: *const i8, n: usize) { strncpy(dest, src, n); }
}

impl AddressSpaceReservation {
    // ----------------------------------------------------------------------------
    // POSIX Address space reservation support.
    //

    pub unsafe fn CreateSubReservation(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        max_permission: OS_MemoryPermission,
    ) -> __Cr_optional_15d95<Self> {
        __Cr_optional_15d95::<Self>::__Cr_new_T_389_124fd(Self::new(address, size))
    }

    pub unsafe fn FreeSubReservation(reservation: Self) -> bool {
        // Nothing to do.
        // Pages allocated inside the reservation must've already been freed.
        true
    }

    pub unsafe fn Allocate(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: OS_MemoryPermission,
    ) -> bool {
        // The region is already mmap'ed, so it just has to be made accessible now.
        if access == os_memory_permission::kNoAccess {
            // Nothing to do. We don't want to call SetPermissions with kNoAccess here
            // as that will for example mark the pages as discardable, which is
            // probably not desired here.
            return true;
        }
        OS::SetPermissions(address, size, access)
    }

    pub unsafe fn Free(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::DecommitPages(address, size)
    }

    // z/OS specific implementation in platform-zos.cc.

    // Darwin specific implementation in platform-darwin.cc.

    pub unsafe fn AllocateShared(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: OS_MemoryPermission,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> bool {
        let prot = GetProtectionFromMemoryPermission(access);
        let fd = handle.GetPlatformHandle();
        mmap(address, size, prot, 1 | 0x10, fd, offset as isize) != usize::MAX as *mut rt::c_void
    }

    pub unsafe fn FreeShared(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        mmap(address, size, 0, 0x10 | 0x20 | 2, -1, 0) == address
    }

    pub unsafe fn SetPermissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: OS_MemoryPermission,
    ) -> bool {
        OS::SetPermissions(address, size, access)
    }

    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: OS_MemoryPermission,
    ) -> bool {
        OS::RecommitPages(address, size, access)
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::DiscardSystemPages(address, size)
    }

    pub unsafe fn DecommitPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::DecommitPages(address, size)
    }
}

// ----------------------------------------------------------------------------
// POSIX thread support.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Thread_PlatformData {
    /// Thread handle for pthread.
    pub thread_: usize,
    /// Synchronizes thread creation
    pub thread_creation_mutex_: Mutex,
}

impl Thread_PlatformData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).thread_creation_mutex_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).thread_ = kNoThread;
        Mutex::ctor(&raw mut (*this).thread_creation_mutex_);
    }
}

impl Thread {
    /// Create new thread.
    pub unsafe fn ctor(this: *mut Self, options: *const Thread_Options) {
        (*this).vptr = &raw const Thread_VTABLE.0.0.slots as *const rt::Table;
        let p_1 = rt::operator_new(size_of::<Thread_PlatformData>()) as *mut Thread_PlatformData;
        Thread_PlatformData::ctor(p_1);
        (*this).data_ = p_1;
        (*this).stack_size_ = (*options).stack_size();
        (*this).priority_ = (*options).priority();
        (*this).start_semaphore_ = std::ptr::null_mut::<Semaphore>();
        let min_stack_size: i32 = 16384;
        if (*this).stack_size_ > 0 {
            (*this).stack_size_ = (*this).stack_size_.max(min_stack_size);
        }
        Self::set_name(this, (*options).name());
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Thread_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).data_.is_null() {
            Thread_PlatformData::dtor((*this).data_);
            rt::operator_delete((*this).data_ as *mut rt::c_void);
        }
    }
}

pub unsafe fn SetThreadName(name: *const i8) {
    // NOLINT
    prctl_dba91(15, name as usize, 0, 0, 0);
}

pub unsafe fn ThreadEntry(arg: *mut rt::c_void) -> *mut rt::c_void {
    Stack::SetCurrentThreadStackStart(Stack::GetCurrentFrameAddress(
        rt::zeroed!(Stack_PreventNonDefaultParameters),
        rt::frame_address(),
    ));
    let thread = arg as *mut Thread;
    // We take the lock here to make sure that pthread_create finished first since
    // we don't know which thread will run first (the original thread or the new
    // one).
    {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*Thread::data(thread)).thread_creation_mutex_));
    }
    SetThreadName(Thread::name(thread));
    match Thread::priority(thread) {
        thread_priority::kBestEffort => {
            setpriority(PRIO_PROCESS as i32, 0, 10);
        }
        thread_priority::kUserVisible => {
            setpriority(PRIO_PROCESS as i32, 0, 1);
        }
        thread_priority::kUserBlocking => {
            setpriority(PRIO_PROCESS as i32, 0, 0);
        }
        thread_priority::kDefault => {}
        _ => {}
    }
    Thread::NotifyStartedAndDispatch(thread);
    std::ptr::null_mut::<rt::c_void>()
}

impl Thread {
    pub unsafe fn set_name(this: *mut Self, name: *const i8) {
        strncpy(&raw mut (*this).name_ as *mut i8, name, size_of::<[i8; Self::kMaxThreadNameLength as usize]>() - 1);
        (*this).name_[15] = 0;
    }

    /// Start new thread by calling the Run() method on the new thread.
    pub unsafe fn Start(this: *mut Self) -> bool {
        rt::local!(attr, pthread_attr_t);
        rt::memset_inline(attr as *mut rt::c_void, 0i32, size_of::<pthread_attr_t>());
        let mut result = pthread_attr_init(attr);
        if result != 0 {
            return false;
        }
        let stack_size = (*this).stack_size_ as usize;
        if stack_size > 0 {
            result = pthread_attr_setstacksize(attr, stack_size);
            if result != 0 {
                pthread_attr_destroy(attr);
                return false;
            }
        }
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).data_).thread_creation_mutex_));
            result = rt::pthread_create(
                &raw mut (*(*this).data_).thread_,
                attr as *const rt::c_void,
                Some(ThreadEntry as unsafe fn(*mut rt::c_void) -> *mut rt::c_void),
                this as *mut rt::c_void,
            );
            if result != 0 || (*(*this).data_).thread_ == kNoThread {
                pthread_attr_destroy(attr);
                return false;
            }
        }
        result = pthread_attr_destroy(attr);
        result == 0
    }

    /// Wait until thread terminates.
    pub unsafe fn Join(this: *mut Self) {
        pthread_join((*(*this).data_).thread_, std::ptr::null_mut::<*mut rt::c_void>());
    }
}

pub unsafe fn PthreadKeyToLocalKey(pthread_key: u32) -> i32 { pthread_key as i32 }

pub unsafe fn LocalKeyToPthreadKey(local_key: i32) -> u32 { local_key as u32 }

impl Thread {
    /// Thread-local storage.
    pub unsafe fn CreateThreadLocalKey() -> i32 {
        let mut key: u32 = 0;
        pthread_key_create(&raw mut key, None);
        let local_key = PthreadKeyToLocalKey(key);
        local_key
    }

    pub unsafe fn DeleteThreadLocalKey(key: i32) {
        let pthread_key = LocalKeyToPthreadKey(key);
        pthread_key_delete(pthread_key);
    }

    pub unsafe fn GetThreadLocal(key: i32) -> *mut rt::c_void {
        let pthread_key = LocalKeyToPthreadKey(key);
        pthread_getspecific(pthread_key)
    }

    pub unsafe fn SetThreadLocal(key: i32, value: *mut rt::c_void) {
        let pthread_key = LocalKeyToPthreadKey(key);
        pthread_setspecific(pthread_key, value);
    }
}

impl Stack {
    /// Return the current thread stack start pointer.
    pub unsafe fn ObtainCurrentThreadStackStart() -> Stack_StackSlot {
        rt::local!(attr, pthread_attr_t);
        let mut error = pthread_getattr_np(pthread_self(), attr);
        if error != 0 {
            // pthread_getattr_np can fail for the main thread.
            // For the main thread we prefer using __libc_stack_end (if it exists) since
            // it generally provides a tighter limit for CSS.
            return Stack_StackSlot::new(*__libc_stack_end.p());
        }
        let mut base = std::ptr::null_mut::<rt::c_void>();
        let mut size: usize = 0;
        error = pthread_attr_getstack(attr, &raw mut base, &raw mut size);
        rt::check!(error == 0, V8_Fatal, c"!error");
        pthread_attr_destroy(attr);
        let stack_start = (base as *mut u8).add(size) as *mut rt::c_void;
        // __libc_stack_end is process global and thus is only valid for
        // the main thread. Check whether this is the main thread by checking
        // __libc_stack_end is within the thread's stack.
        if base <= *__libc_stack_end.p() && *__libc_stack_end.p() <= stack_start {
            return Stack_StackSlot::new(*__libc_stack_end.p());
        }
        Stack_StackSlot::new(stack_start)
    }

    /// Lowest address that the stack can grow to.
    pub unsafe fn ObtainCurrentThreadStackReservedLimit() -> Stack_StackSlot {
        rt::local!(attr, pthread_attr_t);
        let mut error = pthread_getattr_np(pthread_self(), attr);
        if error != 0 {
            return Stack_StackSlot::new(std::ptr::null_mut::<rt::c_void>());
        }
        let mut base = std::ptr::null_mut::<rt::c_void>();
        let mut size: usize = 0;
        error = pthread_attr_getstack(attr, &raw mut base, &raw mut size);
        rt::check!(error == 0, V8_Fatal, c"!error");
        pthread_attr_destroy(attr);
        Stack_StackSlot::new(base)
    }

    /// Sets the TEB's StackLimit and StackBase on Windows.
    pub unsafe fn SetCurrentThreadStackBounds(p1: usize, p2: usize) { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// Returns the current stack top. Works correctly with ASAN and SafeStack.
    ///
    /// GetCurrentStackPosition() should not be inlined, because it works on stack
    /// frames if it were inlined into a function with a huge stack frame it would
    /// return an address significantly above the actual current stack position.
    #[inline(never)]
    pub unsafe fn GetCurrentStackPosition() -> Stack_StackSlot { Stack_StackSlot::new(rt::frame_address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixTimezoneCache_vtable {
    pub LocalTimezone: unsafe fn(*mut PosixTimezoneCache, f64) -> *const i8,
    pub DaylightSavingsOffset: unsafe fn(*mut PosixTimezoneCache, f64) -> f64,
    pub LocalTimeOffset: unsafe fn(*mut PosixTimezoneCache, f64, bool) -> f64,
    pub Clear: unsafe fn(*mut PosixTimezoneCache, TimezoneCache_TimeZoneDetection),
    pub destroy: unsafe fn(*mut PosixTimezoneCache),
    pub delete: unsafe fn(*mut PosixTimezoneCache),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixTimezoneCache {
    pub base: TimezoneCache,
}

pub static PosixTimezoneCache_VTABLE: rt::Const<(rt::VTable<PosixTimezoneCache_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PosixTimezoneCache_vtable {
            LocalTimezone: |p0, p1| rt::pure_virtual(),
            DaylightSavingsOffset: PosixTimezoneCache::DaylightSavingsOffset,
            LocalTimeOffset: |p0, p1, p2| rt::pure_virtual(),
            Clear: PosixTimezoneCache::Clear,
            destroy: PosixTimezoneCache::dtor,
            delete: |p0| unsafe {
                PosixTimezoneCache::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl PosixTimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TimezoneCache::new() };
        this.base.vptr = &raw const PosixTimezoneCache_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self, p1: TimezoneCache_TimeZoneDetection) {}

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TimezoneCache::dtor(this as *mut TimezoneCache); }

    pub const msPerSecond: i32 = 1000;
}
