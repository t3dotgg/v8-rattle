// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-posix.cc, src/base/platform/platform-posix.h

use std::ptr;
use crate::builtin::__va_list_tag;
use crate::imports::{
    __errno_location, __libc_stack_end, _exit_2, abort, close, dlsym, fclose, ferror, fflush, fileno, fopen, fseek,
    ftell, ftruncate, fwrite, getpid, getrusage, localtime_r, madvise, mkstemp, mmap, mprotect, munmap, prctl, prctl_2,
    pthread_attr_destroy, pthread_attr_getstack, pthread_attr_init, pthread_attr_setstacksize, pthread_getattr_np,
    pthread_getspecific, pthread_join, pthread_key_create, pthread_key_delete, pthread_self, pthread_setspecific,
    remove, setpriority, sigaltstack, stderr, stdout, strerror, strncpy, syscall_3, sysconf, tmpfile, unlink, usleep,
    vfprintf,
};
use crate::include::v8_platform::SharedMemoryHandle;
use crate::lib::math::isnan_f64;
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional_3};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_attr_t;
use crate::lib::x86_64_linux_gnu::bits::resource::{PRIO_PROCESS, RUSAGE_SELF};
use crate::lib::x86_64_linux_gnu::bits::ss_flags::SS_DISABLE;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio::vprintf;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::stack_t::stack_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::src::base::abort_mode::{AbortMode, G_ABORT_MODE};
use crate::src::base::lazy_instance::{LazyMutex, LeakyObject};
use crate::src::base::logging::{check, check_eq, check_eq_2, check_ge_2, unreachable, v8_fatal};
use crate::src::base::macros::{Use, aligned_address, round_up_usize, use_};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{
    AddressSpaceReservation, FileMode, MemoryMappedFile, MemoryPermission, OS, PreventNonDefaultParameters, Stack,
    StackSlot, THREAD_VTABLE, Thread, ThreadOptions, ThreadPriority, default_current_frame_address,
};
use crate::src::base::platform::time::{Time, TimeDelta};
use crate::src::base::timezone_cache::{TimezoneCache, TimezoneCacheTimeZoneDetection};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixTimezoneCache {
    pub base: TimezoneCache,
}

rt::derives!(PosixTimezoneCache, base: TimezoneCache);

impl PosixTimezoneCache {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TimezoneCache::new() };
        this.vptr = Ptr::new(rt::table!(POSIX_TIMEZONE_CACHE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn clear(&self, p1: TimezoneCacheTimeZoneDetection) {}

    #[inline]
    pub unsafe fn destroy(&self) { TimezoneCache::destroy(self); }

    pub const MS_PER_SECOND: i32 = 1000;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixTimezoneCacheVtable {
    pub local_timezone: unsafe fn(*mut PosixTimezoneCache, f64) -> *const i8,
    pub daylight_savings_offset: unsafe fn(*mut PosixTimezoneCache, f64) -> f64,
    pub local_time_offset: unsafe fn(*mut PosixTimezoneCache, f64, bool) -> f64,
    pub clear: unsafe fn(*mut PosixTimezoneCache, i32),
    pub destroy: unsafe fn(*mut PosixTimezoneCache),
    pub delete: unsafe fn(*mut PosixTimezoneCache),
}

pub static POSIX_TIMEZONE_CACHE_VTABLE: rt::Const<(rt::VTable<PosixTimezoneCacheVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PosixTimezoneCacheVtable {
            local_timezone: |p0, p1| rt::pure_virtual(),
            daylight_savings_offset: |p0, p1| unsafe { (*p0).daylight_savings_offset(p1) },
            local_time_offset: |p0, p1, p2| rt::pure_virtual(),
            clear: |p0, p1| unsafe { (*p0).clear(TimezoneCacheTimeZoneDetection::from_raw(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

pub const NO_THREAD: usize = 0;

pub static G_GC_FAKE_MMAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::null());

pub unsafe fn get_platform_random_number_generator() -> Ptr<RandomNumberGenerator> {
    if GET_PLATFORM_RANDOM_NUMBER_GENERATOR_OBJECT_GUARD.begin() {
        GET_PLATFORM_RANDOM_NUMBER_GENERATOR_OBJECT.p().construct_random_number_generator();
        GET_PLATFORM_RANDOM_NUMBER_GENERATOR_OBJECT_GUARD.end();
    }
    GET_PLATFORM_RANDOM_NUMBER_GENERATOR_OBJECT.p().get()
}

pub static GET_PLATFORM_RANDOM_NUMBER_GENERATOR_OBJECT: rt::Global<LeakyObject<RandomNumberGenerator>> =
    rt::Global::zeroed();

pub static GET_PLATFORM_RANDOM_NUMBER_GENERATOR_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static RNG_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub const MMAP_FD_OFFSET: i32 = 0;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageType {
    Shared,
    Private,
}

pub unsafe fn get_flags_for_memory_permission(
    access: MemoryPermission,
    page_type: PageType,
    handle: PlatformSharedMemoryHandle,
    fixed: bool,
) -> i32 {
    let mut flags: i32 = 0;
    if !handle.base.has_value() {
        flags |= 0x20;
    }
    if fixed {
        flags |= 0x10;
    }
    flags |= if matches!(page_type, PageType::Shared) { 1 } else { 2 };
    if matches!(access, MemoryPermission::NoAccess | MemoryPermission::NoAccessWillJitLater) {
        flags |= 0x04000;
    }
    flags
}

pub unsafe fn allocate(
    hint: Ptr<rt::c_void>,
    size: usize,
    access: MemoryPermission,
    page_type: PageType,
    handle: PlatformSharedMemoryHandle,
    fixed: bool,
) -> Ptr<rt::c_void> {
    let prot = get_protection_from_memory_permission(access);
    let flags = get_flags_for_memory_permission(access, page_type, handle, fixed);
    let fd: i32 = if handle.base.has_value() { handle.arrow_mut().get_platform_handle() } else { -1 };
    let result = Ptr::new(mmap(hint.raw(), size, prot, flags, fd, MMAP_FD_OFFSET as isize));
    if result == Ptr::new(usize::MAX as *mut rt::c_void) {
        return Ptr::null();
    }
    result
}

/// TODO(v8:10026): Add the right permission flag to make executable pages
/// guarded.
pub unsafe fn get_protection_from_memory_permission(access: MemoryPermission) -> i32 {
    match access {
        MemoryPermission::NoAccess | MemoryPermission::NoAccessWillJitLater => 0,
        MemoryPermission::Read => 1,
        MemoryPermission::ReadWrite => 1 | 2,
        MemoryPermission::ReadWriteExecute => 1 | 2 | 4,
        MemoryPermission::ReadExecute => 1 | 4,
    }
}

pub unsafe fn posix_initialize_common(gc_fake_mmap: Ptr<i8>) { *G_GC_FAKE_MMAP.p().m() = gc_fake_mmap; }

impl OS {
    /// Initialize the OS class.
    /// - gc_fake_mmap: Name of the file for fake gc mmap used in ll_prof.
    pub unsafe fn initialize(gc_fake_mmap: Ptr<i8>) { posix_initialize_common(gc_fake_mmap); }

    /// Check whether CET shadow stack is enabled.
    pub unsafe fn is_hardware_enforced_shadow_stacks_enabled() -> bool { false }

    /// Ensure that an alternative stack is available for signal handlers on the
    /// current thread on platforms that support this. If necessary, this function
    /// will allocate memory for an alternative stack and register it with the OS.
    pub unsafe fn ensure_alternative_signal_stack_is_available_for_current_thread() {
        // sigaltstack() is forbidden on tvOS and its usage causes build errors.

        let mut ss = rt::room!(stack_t);
        let mut old_ss = rt::room!(stack_t);
        rt::memset_inline(ss.p().cast::<rt::c_void>(), 0i32, size_of::<stack_t>());
        rt::memset_inline(old_ss.p().cast::<rt::c_void>(), 0i32, size_of::<stack_t>());
        if sigaltstack(ptr::null(), old_ss.p().raw()) == -1 {
            v8_fatal(
                c"sigaltstack failed with error %d: %s".p(),
                rt::va!(*__errno_location(), Ptr::new(strerror(*__errno_location()))),
            );
        }
        // If an alternative stack is already registered, there's nothing left to do.
        if (old_ss.ss_flags & SS_DISABLE as i32) == 0 {
            return;
        }
        // The default alternative stack size of SIGSTKSZ can be too small (e.g.
        // 8192). For example the profiler signal handler requires a larger stack.
        let stack_size = (1024i32 * 1024) as usize;
        check_ge_2!(stack_size, 8192, c"kStackSize >= 8192");
        // Allocate the alternative stack with guard regions on both sides to
        // ensure that we catch stack overflows (and similar issues) on that stack.
        let page_size = Self::allocate_page_size();
        let allocation_size = stack_size.wrapping_add(2usize.wrapping_mul(page_size));
        let ptr = Self::allocate(
            Ptr::null(),
            allocation_size,
            page_size,
            MemoryPermission::NoAccess,
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
        );
        let _cmp = !ptr.is_null();
        rt::check!(_cmp, v8_fatal, c"ptr != nullptr");
        let stack_ptr = ptr.cast::<i8>().add(page_size).cast::<rt::c_void>();
        check!(
            Self::set_permissions(stack_ptr, stack_size, MemoryPermission::ReadWrite),
            c"SetPermissions(stack_ptr, kStackSize, MemoryPermission::kReadWrite)"
        );
        ss.ss_sp = stack_ptr;
        ss.ss_size = stack_size;
        ss.ss_flags = 0;
        if sigaltstack(ss.p().raw(), ptr::null_mut()) == -1 {
            v8_fatal(
                c"sigaltstack failed with error %d: %s".p(),
                rt::va!(*__errno_location(), Ptr::new(strerror(*__errno_location()))),
            );
        }
    }

    /// Returns the activation frame alignment constraint or zero if
    /// the platform doesn't care. Guaranteed to be a power of two.
    pub unsafe fn activation_frame_alignment() -> i32 {
        // Otherwise we just assume 16 byte alignment, i.e.:
        // - With gcc 4.4 the tree vectorization optimizer can generate code
        //   that requires 16 byte alignment such as movdqa on x86.
        // - Mac OS X, PPC and Solaris (64-bit) activation frames must
        //   be 16 byte-aligned;  see "Mac OS X ABI Function Call Guide"
        16
    }

    pub unsafe fn allocate_page_size() -> usize {
        if PAGE_SIZE_GUARD.begin() {
            *PAGE_SIZE.p().m() = sysconf(_SC_PAGESIZE as i32) as usize;
            PAGE_SIZE_GUARD.end();
        }
        *PAGE_SIZE.p()
    }
}

pub static PAGE_SIZE: rt::Global<usize> = rt::Global::zeroed();

pub static PAGE_SIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl OS {
    pub unsafe fn commit_page_size() -> usize {
        // Commit and allocate page size are the same on posix.
        Self::allocate_page_size()
    }

    pub unsafe fn set_random_mmap_seed(seed: isize) {
        if seed != 0 {
            let _guard = rt::scoped(MutexGuard::new(RNG_MUTEX.p().pointer::<8>()));
            get_platform_random_number_generator().set_seed(seed);
        }
    }

    pub unsafe fn get_random_mmap_addr() -> Ptr<rt::c_void> {
        let mut raw_addr: usize = 0;
        {
            let _guard = rt::scoped(MutexGuard::new(RNG_MUTEX.p().pointer::<8>()));
            get_platform_random_number_generator().next_bytes(raw_addr.p().cast(), size_of::<usize>());
        }
        // Currently available CPUs have 48 bits of virtual addressing.  Truncate
        // the hint address to 46 bits to give the kernel a fighting chance of
        // fulfilling our placement request.
        raw_addr &= 0x3FFFFFFFF000;
        Ptr::new(raw_addr as *mut rt::c_void)
    }

    // TODO(bbudge) Move Cygwin and Fuchsia stuff into platform-specific files.

    pub unsafe fn allocate(
        mut hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        access: MemoryPermission,
        handle: PlatformSharedMemoryHandle,
    ) -> Ptr<rt::c_void> {
        let page_size = Self::allocate_page_size();
        rt::dcheck!(0 == rt::rem(size, page_size));
        rt::dcheck!(0 == rt::rem(alignment, page_size));
        hint = aligned_address(hint, alignment);
        // Add the maximum misalignment so we are guaranteed an aligned base address.
        let mut request_size = size.wrapping_add(alignment.wrapping_sub(page_size));
        request_size = round_up_usize(request_size, Self::allocate_page_size() as isize);
        let page_type = PageType::Private;
        let result = allocate(hint, request_size, access, page_type, handle, false);
        if result.is_null() {
            return Ptr::null();
        }
        // Unmap memory allocated before the aligned base address.
        let base = result.cast::<u8>();
        let aligned_base = Ptr::new(round_up_usize(base.raw() as usize, alignment as isize) as *mut u8);
        if aligned_base != base {
            rt::dcheck!(base < aligned_base);
            let prefix_size = rt::ptr_diff(aligned_base, base) as usize;
            Self::free(base.cast(), prefix_size);
            request_size = request_size.wrapping_sub(prefix_size);
        }
        // Unmap memory allocated after the potentially unaligned end.
        if size != request_size {
            rt::dcheck!(size < request_size);
            let suffix_size = request_size.wrapping_sub(size);
            Self::free(aligned_base.add(size).cast(), suffix_size);
            request_size = request_size.wrapping_sub(suffix_size);
        }
        rt::dcheck!(size == request_size);
        if aligned_base != base && handle.base.has_value() {
            // We have to remap because the base of mapping must correspond to the base
            // of the underlying file.
            // fixed
            let new_base = allocate(aligned_base.cast(), size, access, page_type, handle, true).cast::<u8>();
            if new_base != aligned_base {
                return Ptr::null();
            }
        }
        aligned_base.cast()
    }

    pub unsafe fn allocate_shared(size: usize, access: MemoryPermission) -> Ptr<rt::c_void> {
        rt::dcheck!(0 == rt::rem(size, Self::allocate_page_size()));
        allocate(
            Ptr::null(),
            size,
            access,
            PageType::Shared,
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
            false,
        )
    }

    pub unsafe fn free(address: Ptr<rt::c_void>, size: usize) {
        rt::dcheck!(0 == rt::rem(address.raw() as usize, Self::allocate_page_size()));
        rt::dcheck!(0 == rt::rem(size, Self::allocate_page_size()));
        check_eq!(0, munmap(address.raw(), size), c"0 == munmap(address, size)");
    }

    // Darwin specific implementation in platform-darwin.cc.

    pub unsafe fn allocate_shared_void(
        hint: Ptr<rt::c_void>,
        size: usize,
        access: MemoryPermission,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> Ptr<rt::c_void> {
        rt::dcheck!(0 == rt::rem(size, Self::allocate_page_size()));
        let prot = get_protection_from_memory_permission(access);
        let fd = handle.get_platform_handle();
        let result = Ptr::new(mmap(hint.raw(), size, prot, 1, fd, offset as isize));
        if result == Ptr::new(usize::MAX as *mut rt::c_void) {
            return Ptr::null();
        }
        result
    }

    pub unsafe fn free_shared(address: Ptr<rt::c_void>, size: usize) {
        rt::dcheck!(0 == rt::rem(size, Self::allocate_page_size()));
        check_eq!(0, munmap(address.raw(), size), c"0 == munmap(address, size)");
    }

    pub unsafe fn release(address: Ptr<rt::c_void>, size: usize) {
        rt::dcheck!(0 == rt::rem(address.raw() as usize, Self::commit_page_size()));
        rt::dcheck!(0 == rt::rem(size, Self::commit_page_size()));
        check_eq!(0, munmap(address.raw(), size), c"0 == munmap(address, size)");
    }

    pub unsafe fn set_permissions(address: Ptr<rt::c_void>, size: usize, access: MemoryPermission) -> bool {
        rt::dcheck!(0 == rt::rem(address.raw() as usize, Self::commit_page_size()));
        rt::dcheck!(0 == rt::rem(size, Self::commit_page_size()));
        let prot = get_protection_from_memory_permission(access);
        let ret_ = mprotect(address.raw(), size, prot);
        // Setting permissions can fail if the limit of VMAs is exceeded.
        // Any failure that's not OOM likely indicates a bug in the caller (e.g.
        // using an invalid mapping) so attempt to catch that here to facilitate
        // debugging of these failures.
        if ret_ != 0 {
            check_eq!(12, *__errno_location(), c"12 == (*__errno_location ())");
        }
        if ret_ == 0 && matches!(access, MemoryPermission::NoAccess) {
            // This is advisory; ignore errors and continue execution.
            use_!(Use::new(Ptr::to(&mut Self::discard_system_pages(address, size))));
        }
        ret_ == 0
    }

    /// Make part of the process's data memory read-only.
    pub unsafe fn set_data_read_only(address: Ptr<rt::c_void>, size: usize) {
        check_eq_2!(
            0,
            rt::rem(address.raw() as usize, Self::commit_page_size()),
            c"0 == reinterpret_cast<uintptr_t>(address) % CommitPageSize()"
        );
        check_eq_2!(0, rt::rem(size, Self::commit_page_size()), c"0 == size % CommitPageSize()");
        if mprotect(address.raw(), size, 1) != 0 {
            v8_fatal(
                c"Failed to protect data memory at %p +%zu; error %d\n".p(),
                rt::va!(address, size, *__errno_location()),
            );
        }
    }

    /// Assign a name to a memory region.
    ///
    /// For example on Linux, if the kernel supports this, the name will
    /// afterwards show up in /proc/$pid/maps.
    pub unsafe fn set_memory_region_name(address: Ptr<rt::c_void>, size: usize, name: Ptr<i8>) -> bool {
        prctl(0x53564d41, 0, address.raw(), size, name.raw()) == 0
    }

    // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(address) % commit_page_size());
    // DCHECK_EQ(0, size % commit_page_size());
    pub unsafe fn recommit_pages(address: Ptr<rt::c_void>, size: usize, access: MemoryPermission) -> bool { true }

    // A hint that every page of this range is going to be written to. Where one
    // call can make them all present, that saves a page fault for each.

    pub unsafe fn prepare_for_writing(address: Ptr<rt::c_void>, size: usize) {
        let mask = Self::commit_page_size().wrapping_sub(1);
        let start = address.raw() as usize & !mask;
        let end = (address.raw() as usize).wrapping_add(size);
        // Linux before 5.14 doesn't know this, and then the pages come one by one.
        madvise(Ptr::new(start as *mut rt::c_void).raw(), end.wrapping_sub(start).wrapping_add(mask) & !mask, 23);
    }

    pub unsafe fn discard_system_pages(address: Ptr<rt::c_void>, size: usize) -> bool {
        // Roughly based on PartitionAlloc's DiscardSystemPagesInternal
        // (base/allocator/partition_allocator/page_allocator_internals_posix.h)
        rt::dcheck!(0 == rt::rem(address.raw() as usize, Self::commit_page_size()));
        rt::dcheck!(0 == rt::rem(size, Self::commit_page_size()));
        let ret_ = madvise(address.raw(), size, 4);
        // madvise with MADV_DONTNEED only fails on illegal parameters. That's a bug
        // in the caller.
        check_eq!(0, ret_, c"0 == ret");
        true
    }

    /// See AIX version for details.
    pub unsafe fn decommit_pages(address: Ptr<rt::c_void>, size: usize) -> bool {
        rt::dcheck!(0 == rt::rem(address.raw() as usize, Self::commit_page_size()));
        rt::dcheck!(0 == rt::rem(size, Self::commit_page_size()));
        // From https://pubs.opengroup.org/onlinepubs/9699919799/functions/mmap.html:
        // "If a MAP_FIXED request is successful, then any previous mappings [...] for
        // those whole pages containing any part of the address range [pa,pa+len)
        // shall be removed, as if by an appropriate call to munmap(), before the new
        // mapping is established." As a consequence, the memory will be
        // zero-initialized on next access.
        let ret_ = Ptr::new(mmap(address.raw(), size, 0, 0x10 | 0x20 | 2, -1, 0));
        if ret_ == Ptr::new(usize::MAX as *mut rt::c_void) {
            // Decommitting pages can fail if the limit of VMAs is exceeded.
            check_eq!(12, *__errno_location(), c"12 == (*__errno_location ())");
            return false;
        }
        check_eq!(ret_, address, c"ret == address");
        true
    }

    pub unsafe fn seal_pages(address: Ptr<rt::c_void>, size: usize) -> bool { false }

    pub unsafe fn can_reserve_address_space() -> bool { true }

    pub unsafe fn create_address_space_reservation(
        hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        max_permission: MemoryPermission,
        handle: PlatformSharedMemoryHandle,
    ) -> optional_3<AddressSpaceReservation> {
        // On POSIX, address space reservations are backed by private memory mappings.
        let mut permission = MemoryPermission::NoAccess;
        if matches!(max_permission, MemoryPermission::ReadWriteExecute) {
            permission = MemoryPermission::NoAccessWillJitLater;
        }
        let mut reservation = Self::allocate(hint, size, alignment, permission, handle);
        if reservation.is_null() && matches!(permission, MemoryPermission::NoAccessWillJitLater) {
            // Retry without MAP_JIT, for example in case we are running on an old OS X.
            permission = MemoryPermission::NoAccess;
            reservation = Self::allocate(hint, size, alignment, permission, handle);
        }
        if reservation.is_null() {
            return optional_3::new();
        }
        optional_3::from_value(AddressSpaceReservation::new(reservation, size))
    }

    pub unsafe fn free_address_space_reservation(reservation: AddressSpaceReservation) {
        Self::free(reservation.base(), reservation.size());
    }

    // Darwin specific implementation in platform-darwin.cc.

    /// Helpers to create shared memory objects. Currently only used for testing.
    /// Need to disable CFI_ICALL due to the indirect call to memfd_create.
    pub unsafe fn create_shared_memory_handle_for_testing(size: usize) -> PlatformSharedMemoryHandle {
        // Use memfd_create if available, otherwise mkstemp.
        let memfd_create: Option<unsafe fn(*const i8, u32) -> i32> =
            rt::fn_from_address(Ptr::new(dlsym(ptr::null_mut(), c"memfd_create".as_ptr())).raw() as usize);
        let mut fd: i32 = -1;
        if memfd_create.is_some() {
            fd = rt::known(memfd_create)(c"V8MemFDForTesting".as_ptr(), 0);
        }
        if fd == -1 {
            let mut filename: [i8; 36] = const { rt::chars(b"/tmp/v8_tmp_file_for_testing_XXXXXX") };
            fd = mkstemp(filename.p().raw() as *mut i8);
            if fd != -1 {
                check_eq!(0, unlink(filename.p().raw() as *const i8), c"0 == unlink(filename)");
            }
        }
        if fd == -1 {
            return PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT);
        }
        check_eq!(0, ftruncate(fd, size as isize), c"0 == ftruncate(fd, size)");
        PlatformSharedMemoryHandle::from_value(SharedMemoryHandle::from_platform_handle(fd))
    }

    pub unsafe fn destroy_shared_memory_handle(handle: SharedMemoryHandle) {
        let fd = handle.get_platform_handle();
        check_eq!(0, close(fd), c"0 == close(fd)");
    }

    pub unsafe fn has_lazy_commits() -> bool { true }

    pub unsafe fn get_gc_fake_m_map_file() -> Ptr<i8> { *G_GC_FAKE_MMAP.p() }

    /// Sleep for a specified time interval.
    pub unsafe fn sleep(interval: TimeDelta) { usleep(interval.in_microseconds() as u32); }

    /// Abort the current process.
    pub unsafe fn abort() -> ! {
        match *G_ABORT_MODE.p() {
            AbortMode::ExitWithSuccessAndIgnoreDcheckFailures => {
                _exit_2(0);
            }
            AbortMode::ExitWithFailureAndIgnoreDcheckFailures => {
                _exit_2(-1);
            }
            AbortMode::ImmediateCrash => {
                AbortClosure { _empty: 0 }.call();
                rt::unreachable();
            }
            AbortMode::ExitIfNoSecurityImpact | AbortMode::Default => {}
        }
        // Redirect to std abort to signal abnormal program termination.
        abort()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortClosure {
    pub _empty: u8,
}

impl AbortClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

impl OS {
    /// Debug break.
    pub unsafe fn debug_break() { rt::debug_break(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixMemoryMappedFile {
    pub base: MemoryMappedFile,
    pub file: Ptr<IOFILE>,
    pub memory: Ptr<rt::c_void>,
    pub size: usize,
}

rt::derives!(PosixMemoryMappedFile, base: MemoryMappedFile);

impl PosixMemoryMappedFile {
    #[inline]
    pub unsafe fn new(file: Ptr<IOFILE>, memory: Ptr<rt::c_void>, size: usize) -> Self {
        let mut this = Self { base: MemoryMappedFile::new(), file, memory, size };
        this.vptr = Ptr::new(rt::table!(POSIX_MEMORY_MAPPED_FILE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn memory(&self) -> Ptr<rt::c_void> { self.memory }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PosixMemoryMappedFileVtable {
    pub destroy: unsafe fn(*mut PosixMemoryMappedFile),
    pub delete: unsafe fn(*mut PosixMemoryMappedFile),
    pub memory: unsafe fn(*const PosixMemoryMappedFile) -> *mut rt::c_void,
    pub size: unsafe fn(*const PosixMemoryMappedFile) -> usize,
}

pub static POSIX_MEMORY_MAPPED_FILE_VTABLE: rt::Const<(rt::VTable<PosixMemoryMappedFileVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PosixMemoryMappedFileVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            memory: |p0| unsafe { (*p0).memory().raw() },
            size: |p0| unsafe { (*p0).size() },
        },
    },));

impl MemoryMappedFile {
    pub unsafe fn open(name: Ptr<i8>, mode: FileMode) -> Ptr<Self> {
        let fopen_mode: Ptr<i8> = if matches!(mode, FileMode::ReadOnly) { c"r".p() } else { c"r+".p() };
        rt::local!(statbuf, stat);
        // Make sure path exists and is not a directory.
        if crate::lib::x86_64_linux_gnu::sys::stat::stat(name.raw(), statbuf.raw()) == 0
            && !((statbuf.st_mode & 0o170000) == 0o040000)
        {
            let file = Ptr::new(fopen(name.raw(), fopen_mode.raw()));
            if !file.is_null() {
                if fseek(file.raw(), 0, 2) == 0 {
                    let size = ftell(file.raw()); // NOLINT(runtime/int)
                    if size == 0 {
                        return rt::new_at(
                            rt::operator_new(size_of::<PosixMemoryMappedFile>()).cast::<PosixMemoryMappedFile>(),
                            PosixMemoryMappedFile::new(file, Ptr::null(), 0),
                        )
                        .cast();
                    }
                    if size > 0 {
                        let mut prot: i32 = 1;
                        let mut flags: i32 = 2;
                        if matches!(mode, FileMode::ReadWrite) {
                            prot |= 2;
                            flags = 1;
                        }
                        let memory = Ptr::new(mmap(
                            OS::get_random_mmap_addr().raw(),
                            size as usize,
                            prot,
                            flags,
                            fileno(file.raw()),
                            0,
                        ));
                        if memory != Ptr::new(usize::MAX as *mut rt::c_void) {
                            return rt::new_at(
                                rt::operator_new(size_of::<PosixMemoryMappedFile>()).cast::<PosixMemoryMappedFile>(),
                                PosixMemoryMappedFile::new(file, memory, size as usize),
                            )
                            .cast();
                        }
                    }
                }
                fclose(file.raw());
            }
        }
        Ptr::null()
    }

    pub unsafe fn create(name: Ptr<i8>, size: usize, initial: Ptr<rt::c_void>) -> Ptr<Self> {
        let file = Ptr::new(fopen(name.raw(), c"w+".as_ptr()));
        if !file.is_null() {
            if size == 0 {
                return rt::new_at(
                    rt::operator_new(size_of::<PosixMemoryMappedFile>()).cast::<PosixMemoryMappedFile>(),
                    PosixMemoryMappedFile::new(file, Ptr::null(), 0),
                )
                .cast();
            }
            let result = fwrite(initial.raw(), 1, size, file.raw());
            if result == size && ferror(file.raw()) == 0 {
                let memory = Ptr::new(mmap(OS::get_random_mmap_addr().raw(), result, 1 | 2, 1, fileno(file.raw()), 0));
                if memory != Ptr::new(usize::MAX as *mut rt::c_void) {
                    return rt::new_at(
                        rt::operator_new(size_of::<PosixMemoryMappedFile>()).cast::<PosixMemoryMappedFile>(),
                        PosixMemoryMappedFile::new(file, memory, result),
                    )
                    .cast();
                }
            }
            fclose(file.raw());
        }
        Ptr::null()
    }
}

impl PosixMemoryMappedFile {
    pub unsafe fn destroy(&self) {
        if !self.memory.is_null() {
            OS::free(self.memory, round_up_usize(self.size, OS::allocate_page_size() as isize));
        }
        fclose(self.file.raw());
        MemoryMappedFile::destroy(self);
    }
}

impl OS {
    pub unsafe fn get_current_process_id() -> i32 { getpid() }

    pub unsafe fn get_current_thread_id_internal() -> i32 { syscall_3(186) as i32 }

    pub unsafe fn exit_process(exit_code: i32) -> ! {
        // Use _exit instead of exit to avoid races between isolate
        // threads and static destructors.
        fflush((*stdout.p()).raw());
        fflush((*stderr.p()).raw());
        _exit_2(exit_code)
    }

    // ----------------------------------------------------------------------------
    // POSIX date/time support.

    /// Returns the accumulated user time for thread. This routine
    /// can be used for profiling. The implementation should
    /// strive for high-precision timer resolution, preferable
    /// micro-second resolution.
    pub unsafe fn get_user_time(secs: Ptr<u32>, usecs: Ptr<u32>) -> i32 {
        rt::local!(usage, rusage);
        if getrusage(RUSAGE_SELF, usage.raw()) < 0 {
            return -1;
        }
        *secs.m() = usage.ru_utime.tv_sec as u32;
        *usecs.m() = usage.ru_utime.tv_usec as u32;
        0
    }

    /// Obtain the peak memory usage in kilobytes
    pub unsafe fn get_peak_memory_usage_kb() -> i32 {
        rt::local!(usage, rusage);
        if getrusage(RUSAGE_SELF, usage.raw()) < 0 {
            return -1;
        }
        // Most other cases (at least Linux, IOS, return kilobytes)
        usage.ru_maxrss as i32
    }

    /// Returns current time as the number of milliseconds since
    /// 00:00:00 UTC, January 1, 1970.
    pub unsafe fn time_current_millis() -> f64 { Time::now().to_js_time() }
}

impl PosixTimezoneCache {
    pub unsafe fn daylight_savings_offset(&self, time: f64) -> f64 {
        if isnan_f64(time) {
            return f64::NAN;
        }
        let mut tv: isize = rt::f64_to_isize(rt::math::floor(time / Self::MS_PER_SECOND as f64));
        let mut tm = rt::room!(tm);
        let t = Ptr::new(localtime_r(tv.p().raw(), tm.p().raw()));
        if t.is_null() {
            return f64::NAN;
        }
        (if t.tm_isdst > 0 { 3600 * Self::MS_PER_SECOND } else { 0i32 }) as f64
    }
}

impl OS {
    /// Returns last OS error.
    pub unsafe fn get_last_error() -> i32 { *__errno_location() }

    // ----------------------------------------------------------------------------
    // POSIX stdio support.

    pub unsafe fn f_open(path: Ptr<i8>, mode: Ptr<i8>) -> Ptr<IOFILE> {
        let file = Ptr::new(fopen(path.raw(), mode.raw()));
        if file.is_null() {
            return Ptr::null();
        }
        rt::local!(file_stat, stat);
        if fstat(fileno(file.raw()), file_stat.raw()) != 0 {
            fclose(file.raw());
            return Ptr::null();
        }
        let is_regular_file = (file_stat.st_mode & 0o100000) != 0;
        if is_regular_file {
            return file;
        }
        fclose(file.raw());
        Ptr::null()
    }

    pub unsafe fn remove(path: Ptr<i8>) -> bool { remove(path.raw()) == 0 }

    pub unsafe fn directory_separator() -> i8 { b'/' as i8 }

    pub unsafe fn is_directory_separator(ch: i8) -> bool { ch == Self::directory_separator() }

    /// Opens a temporary file, the file is auto removed on close.
    pub unsafe fn open_temporary_file() -> Ptr<IOFILE> { Ptr::new(tmpfile()) }
}

pub static LOG_FILE_OPEN_MODE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"w+".as_ptr()));

impl OS {
    #[cfg(not(feature = "libv8.so"))]
    /// Print output to console. This is mostly used for debugging output.
    /// On platforms that has standard terminal output, the output
    /// should go to stdout.
    pub unsafe fn print(format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        Self::v_print(format, args.p().cast());
    }

    pub unsafe fn v_print(format: Ptr<i8>, args: Ptr<__va_list_tag>) { vprintf(format.raw(), args.raw()); }

    #[cfg(not(feature = "libv8.so"))]
    /// Print output to a file. This is mostly used for debugging output.
    pub unsafe fn f_print(out: Ptr<IOFILE>, format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        Self::vf_print(out, format, args.p().cast());
    }

    pub unsafe fn vf_print(out: Ptr<IOFILE>, format: Ptr<i8>, args: Ptr<__va_list_tag>) {
        vfprintf(out.raw(), format.raw(), args.raw());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Print error output to console. This is mostly used for error message
    /// output. On platforms that has standard terminal output, the output
    /// should go to stderr.
    pub unsafe fn print_error(format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        Self::v_print_error(format, args.p().cast());
        fflush((*stderr.p()).raw());
    }

    pub unsafe fn v_print_error(format: Ptr<i8>, args: Ptr<__va_list_tag>) {
        vfprintf((*stderr.p()).raw(), format.raw(), args.raw());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Safe formatting print. Ensures that str is always null-terminated.
    /// Returns the number of chars written, or -1 if output was truncated.
    pub unsafe fn snprintf(str_: Ptr<i8>, length: usize, format: Ptr<i8>, va_: rt::Varargs) -> i32 {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        let result = Self::vsnprintf(str_, length, format, args.p().cast());
        result
    }

    pub unsafe fn vsnprintf(str_: Ptr<i8>, length: usize, format: Ptr<i8>, args: Ptr<__va_list_tag>) -> i32 {
        let n = vsnprintf(str_.raw(), length, format.raw(), args.raw());
        if n < 0 || n as usize >= length {
            // If the length is zero, the assignment fails.
            if length > 0 {
                *str_.add(length - 1).m() = 0;
            }
            -1
        } else {
            n
        }
    }

    // ----------------------------------------------------------------------------
    // POSIX string support.

    pub unsafe fn str_n_cpy(dest: Ptr<i8>, length: usize, src: Ptr<i8>, n: usize) { strncpy(dest.raw(), src.raw(), n); }
}

impl AddressSpaceReservation {
    // ----------------------------------------------------------------------------
    // POSIX Address space reservation support.

    // DCHECK(Contains(address, size));
    // DCHECK_EQ(0, size % OS::allocate_page_size());
    // DCHECK_EQ(0, reinterpret_cast<uintptr_t>(address) % OS::allocate_page_size());
    pub unsafe fn create_sub_reservation(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        max_permission: MemoryPermission,
    ) -> optional_3<Self> {
        optional_3::from_value(Self::new(address, size))
    }

    pub unsafe fn free_sub_reservation(reservation: Self) -> bool {
        // Nothing to do.
        // Pages allocated inside the reservation must've already been freed.
        true
    }

    pub unsafe fn allocate(&self, address: Ptr<rt::c_void>, size: usize, access: MemoryPermission) -> bool {
        // The region is already mmap'ed, so it just has to be made accessible now.
        // DCHECK(Contains(address, size));
        if matches!(access, MemoryPermission::NoAccess) {
            // Nothing to do. We don't want to call set_permissions with NoAccess here
            // as that will for example mark the pages as discardable, which is
            // probably not desired here.
            return true;
        }
        OS::set_permissions(address, size, access)
    }

    // DCHECK(Contains(address, size));
    pub unsafe fn free(&self, address: Ptr<rt::c_void>, size: usize) -> bool { OS::decommit_pages(address, size) }

    // z/OS specific implementation in platform-zos.cc.

    // Darwin specific implementation in platform-darwin.cc.

    pub unsafe fn allocate_shared(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: MemoryPermission,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> bool {
        // DCHECK(Contains(address, size));
        let prot = get_protection_from_memory_permission(access);
        let fd = handle.get_platform_handle();
        Ptr::new(mmap(address.raw(), size, prot, 1 | 0x10, fd, offset as isize))
            != Ptr::new(usize::MAX as *mut rt::c_void)
    }

    pub unsafe fn free_shared(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        // DCHECK(Contains(address, size));
        Ptr::new(mmap(address.raw(), size, 0, 0x10 | 0x20 | 2, -1, 0)) == address
    }

    // DCHECK(Contains(address, size));
    pub unsafe fn set_permissions(&self, address: Ptr<rt::c_void>, size: usize, access: MemoryPermission) -> bool {
        OS::set_permissions(address, size, access)
    }

    // DCHECK(Contains(address, size));
    pub unsafe fn recommit_pages(&self, address: Ptr<rt::c_void>, size: usize, access: MemoryPermission) -> bool {
        OS::recommit_pages(address, size, access)
    }

    // DCHECK(Contains(address, size));
    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        OS::discard_system_pages(address, size)
    }

    // DCHECK(Contains(address, size));
    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        OS::decommit_pages(address, size)
    }
}

// ----------------------------------------------------------------------------
// POSIX thread support.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadPlatformData {
    /// Thread handle for pthread.
    pub thread: usize,
    /// Synchronizes thread creation
    pub thread_creation_mutex: Mutex,
}

impl ThreadPlatformData {
    #[inline]
    pub unsafe fn destroy(&self) { self.thread_creation_mutex.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().thread = NO_THREAD;
        self.thread_creation_mutex.construct();
    }
}

impl Thread {
    /// Create new thread.
    pub unsafe fn construct(&self, options: Ptr<ThreadOptions>) {
        self.m().vptr = Ptr::new(rt::table!(THREAD_VTABLE));
        let p = rt::operator_new(size_of::<ThreadPlatformData>()).cast::<ThreadPlatformData>();
        p.construct();
        self.m().data = p;
        self.m().stack_size = options.stack_size();
        self.m().priority = options.priority();
        self.m().start_semaphore = Ptr::null();
        let min_stack_size: i32 = 16384;
        if self.stack_size > 0 {
            self.m().stack_size = self.stack_size.max(min_stack_size);
        }
        self.set_name(options.name());
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(THREAD_VTABLE));
        if !self.data.is_null() {
            self.data.destroy();
            rt::operator_delete(self.data.cast::<rt::c_void>());
        }
    }
}

pub unsafe fn set_thread_name(name: Ptr<i8>) {
    // NOLINT
    prctl_2(15, name.raw() as usize, 0, 0, 0);
}

pub unsafe fn thread_entry(arg: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
    Stack::set_current_thread_stack_start(Stack::get_current_frame_address(
        rt::zeroed!(PreventNonDefaultParameters),
        default_current_frame_address!(),
    ));
    let thread = arg.cast::<Thread>();
    // We take the lock here to make sure that pthread_create finished first since
    // we don't know which thread will run first (the original thread or the new
    // one).
    {
        let _lock_guard = rt::scoped(MutexGuard::new(thread.data().thread_creation_mutex.p()));
    }
    set_thread_name(thread.name());
    match thread.priority() {
        ThreadPriority::BestEffort => {
            setpriority(PRIO_PROCESS as i32, 0, 10);
        }
        ThreadPriority::UserVisible => {
            setpriority(PRIO_PROCESS as i32, 0, 1);
        }
        ThreadPriority::UserBlocking => {
            setpriority(PRIO_PROCESS as i32, 0, 0);
        }
        ThreadPriority::Default => {}
    }
    rt::dcheck!(thread.data().thread != NO_THREAD);
    thread.notify_started_and_dispatch();
    Ptr::null()
}

pub unsafe fn thread_entry_plain(p0: *mut rt::c_void) -> *mut rt::c_void { thread_entry(Ptr::new(p0)).raw() }

impl Thread {
    pub unsafe fn set_name(&self, name: Ptr<i8>) {
        strncpy(
            self.name.p().raw() as *mut i8,
            name.raw(),
            size_of::<[i8; Self::MAX_THREAD_NAME_LENGTH as usize]>() - 1,
        );
        self.m().name[size_of::<[i8; Self::MAX_THREAD_NAME_LENGTH as usize]>() - 1] = 0;
    }

    /// Start new thread by calling the Run() method on the new thread.
    pub unsafe fn start(&self) -> bool {
        rt::local!(attr, pthread_attr_t);
        rt::memset_inline(attr.cast::<rt::c_void>(), 0i32, size_of::<pthread_attr_t>());
        let mut result = pthread_attr_init(attr.raw());
        if result != 0 {
            return false;
        }
        let stack_size = self.stack_size as usize;
        if stack_size > 0 {
            result = pthread_attr_setstacksize(attr.raw(), stack_size);
            if result != 0 {
                pthread_attr_destroy(attr.raw());
                return false;
            }
        }
        {
            let _lock_guard = rt::scoped(MutexGuard::new(self.data.thread_creation_mutex.p()));
            result = rt::pthread_create(
                self.data.thread.p().raw(),
                attr.raw() as *mut rt::c_void,
                Some(thread_entry_plain as unsafe fn(*mut rt::c_void) -> *mut rt::c_void),
                self.p().raw() as *mut rt::c_void,
            );
            if result != 0 || self.data.thread == NO_THREAD {
                pthread_attr_destroy(attr.raw());
                return false;
            }
        }
        result = pthread_attr_destroy(attr.raw());
        result == 0
    }

    /// Wait until thread terminates.
    pub unsafe fn join(&self) { pthread_join(self.data.thread, ptr::null_mut()); }
}

pub unsafe fn pthread_key_to_local_key(pthread_key: u32) -> i32 { pthread_key as i32 }

pub unsafe fn local_key_to_pthread_key(local_key: i32) -> u32 { local_key as u32 }

impl Thread {
    /// Thread-local storage.
    pub unsafe fn create_thread_local_key() -> i32 {
        let mut key: u32 = 0;
        pthread_key_create(key.p().raw(), None);
        // DCHECK_EQ(0, result);
        let local_key = pthread_key_to_local_key(key);
        local_key
    }

    pub unsafe fn delete_thread_local_key(key: i32) {
        let pthread_key = local_key_to_pthread_key(key);
        pthread_key_delete(pthread_key);
        // DCHECK_EQ(0, result);
    }

    pub unsafe fn get_thread_local(key: i32) -> Ptr<rt::c_void> {
        let pthread_key = local_key_to_pthread_key(key);
        Ptr::new(pthread_getspecific(pthread_key))
    }

    pub unsafe fn set_thread_local(key: i32, value: Ptr<rt::c_void>) {
        let pthread_key = local_key_to_pthread_key(key);
        pthread_setspecific(pthread_key, value.raw());
        // DCHECK_EQ(0, result);
    }
}

impl Stack {
    /// Return the current thread stack start pointer.
    pub unsafe fn obtain_current_thread_stack_start() -> StackSlot {
        // For the main thread, pthread_getattr_np reads /proc/self/maps, where the
        // kernel prints a line for each of the process's mappings, and we return
        // __libc_stack_end in the end anyway. The thread whose id is the process's is
        // the main thread, except in a child that another thread has forked: that one
        // goes on with the stack of its parent, which is far from __libc_stack_end.
        let maximum_distance: usize = 128 << 20;
        let main_stack_start = (*__libc_stack_end.p()).raw() as usize;
        let frame = Ptr::new(rt::frame_address()).raw() as usize;
        if OS::get_current_thread_id() == getpid()
            && frame <= main_stack_start
            && main_stack_start.wrapping_sub(frame) < maximum_distance
        {
            return StackSlot::new(*__libc_stack_end.p());
        }
        rt::local!(attr, pthread_attr_t);
        let mut error = pthread_getattr_np(pthread_self(), attr.raw());
        if error != 0 {
            // DCHECK(MainThreadIsCurrentThread());
            // pthread_getattr_np can fail for the main thread.
            // For the main thread we prefer using __libc_stack_end (if it exists) since
            // it generally provides a tighter limit for CSS.
            return StackSlot::new(*__libc_stack_end.p());
        }
        let mut base = Ptr::<rt::c_void>::null();
        let mut size: usize = 0;
        error = pthread_attr_getstack(attr.raw(), base.p().raw(), size.p().raw());
        check!(error == 0, c"!error");
        pthread_attr_destroy(attr.raw());
        let stack_start = base.cast::<u8>().add(size).cast::<rt::c_void>();
        // __libc_stack_end is process global and thus is only valid for
        // the main thread. Check whether this is the main thread by checking
        // __libc_stack_end is within the thread's stack.
        if base <= *__libc_stack_end.p() && *__libc_stack_end.p() <= stack_start {
            // DCHECK(MainThreadIsCurrentThread());
            return StackSlot::new(*__libc_stack_end.p());
        }
        StackSlot::new(stack_start)
    }

    /// Lowest address that the stack can grow to.
    pub unsafe fn obtain_current_thread_stack_reserved_limit() -> StackSlot {
        rt::local!(attr, pthread_attr_t);
        let mut error = pthread_getattr_np(pthread_self(), attr.raw());
        if error != 0 {
            // DCHECK(MainThreadIsCurrentThread());
            return StackSlot::new(Ptr::null());
        }
        let mut base = Ptr::<rt::c_void>::null();
        let mut size: usize = 0;
        error = pthread_attr_getstack(attr.raw(), base.p().raw(), size.p().raw());
        check!(error == 0, c"!error");
        pthread_attr_destroy(attr.raw());
        StackSlot::new(base)
    }

    /// Sets the TEB's stack_limit and StackBase on Windows.
    pub unsafe fn set_current_thread_stack_bounds(p1: usize, p2: usize) { unreachable!() }

    /// Returns the current stack top. Works correctly with ASAN and SafeStack.
    ///
    /// get_current_stack_position() should not be inlined, because it works on stack
    /// frames if it were inlined into a function with a huge stack frame it would
    /// return an address significantly above the actual current stack position.
    #[inline(never)]
    pub unsafe fn get_current_stack_position() -> StackSlot { StackSlot::new(Ptr::new(rt::frame_address())) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/base/platform/platform_posix.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
