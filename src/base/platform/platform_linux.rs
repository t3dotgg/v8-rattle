// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-linux.cc, src/base/platform/platform-linux.h

use crate::imports::{
    __errno_location, close, fclose, fileno, fopen, mmap, mprotect, mremap, open64, strerror, syscall_2, sysconf, uname,
};
use crate::include::v8_platform::{PagePermissions, bitor_assign};
use crate::lib::functional::function_3;
use crate::lib::memory::{UniquePtrMemoryRegion, allocator, make_unique};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::lib::x86_64_linux_gnu::sys::sysmacros::gnu_dev_makedev;
use crate::lib::x86_64_linux_gnu::sys::utsname::utsname;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_void, unreachable, v8_fatal};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::platform::{MemoryPermission, OS, OSMemoryRange, SharedLibraryAddress};
use crate::src::base::platform::platform_posix::get_protection_from_memory_permission;
use crate::src::base::platform::platform_posix_time::PosixDefaultTimezoneCache;
use crate::src::base::timezone_cache::TimezoneCache;

/// Represents a memory region, as parsed from /proc/PID/maps.
/// Visible for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegion {
    pub start: usize,
    pub end: usize,
    pub raw_permissions: [i8; 5],
    pub permissions: PagePermissions,
    pub offset: usize,
    pub dev: usize,
    pub inode: usize,
    pub pathname: [i8; MemoryRegion::MAX_PATHNAME_SIZE],
}

impl MemoryRegion {
    pub const MAX_PATHNAME_SIZE: usize = 128;
}

/// A /proc/self/maps parser that is safe to use in signal handlers.
/// It uses only async-signal-safe functions (open, read, close).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSafeMapsParser {
    pub fd: i32,
    pub should_close_fd: bool,
    pub buffer: [i8; SignalSafeMapsParser::BUFFER_SIZE],
    pub buffer_pos: isize,
    pub buffer_end: isize,
}

impl SignalSafeMapsParser {
    /// Returns true if the file was successfully opened.
    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool { (*this).fd >= 0 }

    pub const BUFFER_SIZE: usize = 1024;
}

impl rt::Destroy for SignalSafeMapsParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut SignalSafeMapsParser) { SignalSafeMapsParser::destroy(this) }
}

impl OS {
    // Platform-specific code for Linux goes here. For the POSIX-compatible
    // parts, the implementation is in platform-posix.cc.

    // Ubuntu Dapper requires memory pages to be marked as
    // executable. Otherwise, OS raises an exception when executing code
    // in that page.

    // We define this to support building against versions that do not yet expose
    // it. Instead, we check at runtime in KernelSupportsRemapDontUnmap.

    pub unsafe fn create_timezone_cache() -> *mut TimezoneCache {
        &raw mut (*rt::new_at(
            rt::operator_new(size_of::<PosixDefaultTimezoneCache>()) as *mut PosixDefaultTimezoneCache,
            PosixDefaultTimezoneCache::new(),
        ))
        .base
        .base
    }

    /// Support for the profiler.  Notifies the external profiling
    /// process that a code moving garbage collection starts.  Can do
    /// nothing, in which case the code objects must not move (e.g., by
    /// using --never-compact) if accurate profiling is desired.
    pub unsafe fn signal_code_moving_gc() {
        // Support for ll_prof.py.
        //
        // The Linux profiler built into the kernel logs all mmap's with
        // PROT_EXEC so that analysis tools can properly attribute ticks. We
        // do a mmap with a name known by ll_prof.py and immediately munmap
        // it. This injects a GC marker into the stream of events generated
        // by the kernel and allows us to synchronize V8 code log and the
        // kernel log.
        let size = sysconf(_SC_PAGESIZE as i32); // NOLINT(runtime/int)
        let f = fopen(Self::get_gc_fake_m_map_file(), c"w+".as_ptr());
        if f.is_null() {
            v8_fatal(
                c"Failed to open %s: %s".as_ptr(),
                rt::va!(Self::get_gc_fake_m_map_file(), strerror(*__errno_location())),
            );
        }
        let addr = mmap(Self::get_random_mmap_addr(), size as usize, 1 | 4, 2, fileno(f), 0);
        Self::free(addr, size as usize);
        fclose(f);
    }

    pub unsafe fn adjust_scheduling_params() {}

    pub unsafe fn remap_shared(
        old_address: *mut rt::c_void,
        new_address: *mut rt::c_void,
        size: usize,
    ) -> *mut rt::c_void {
        let result = mremap(old_address, 0, size, 2 | 1, new_address);
        if result == usize::MAX as *mut rt::c_void {
            return std::ptr::null_mut::<rt::c_void>();
        }
        result
    }

    /// Find the first gap between existing virtual memory ranges that has enough
    /// space to place a region with minimum_size within (boundary_start,
    /// boundary_end)
    pub unsafe fn get_first_free_memory_range_within(
        boundary_start: usize,
        boundary_end: usize,
        minimum_size: usize,
        alignment: usize,
    ) -> optional<OSMemoryRange> {
        let mut result = optional::<OSMemoryRange>::new();
        rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
        if !SignalSafeMapsParser::is_valid(parser) {
            return optional::new();
        }
        // Search for the gaps between existing virtual memory (vm) areas. If the gap
        // contains enough space for the requested-size range that is within the
        // boundary, push the overlapped memory range to the vector.
        let mut gap_start: usize = 0;
        // This loop will terminate once the scanning hits an EOF or reaches the gap
        // at the higher address to the end of boundary.
        loop {
            let mut entry = SignalSafeMapsParser::next(parser);
            if !optional::<MemoryRegion>::to_bool_3(&raw const entry) {
                break;
            }
            // Visit the gap at the lower address to this vm.
            let gap_end = (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).start;
            // Skip the gaps at the lower address to the start of boundary.
            if gap_end > boundary_start {
                // The available area is the overlap of the gap and boundary. Push
                // the overlapped memory range to the vector if there is enough space.
                let overlap_start = round_up_usize(gap_start.max(boundary_start), alignment as isize);
                let overlap_end = round_down_usize(gap_end.min(boundary_end), alignment as isize);
                if overlap_start < overlap_end && overlap_end.wrapping_sub(overlap_start) >= minimum_size {
                    optional::<OSMemoryRange>::assign_v_2(
                        &raw mut result,
                        OSMemoryRange { start: overlap_start, end: overlap_end },
                    );
                    break;
                }
            }
            // Continue to visit the next gap.
            gap_start = (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).end;
            if gap_start >= boundary_end {
                break;
            }
        }
        result
    }
}

/// Parses /proc/self/maps.
pub unsafe fn parse_proc_self_maps(
    fp: *mut IOFILE,
    predicate: *mut function_3<*const MemoryRegion>,
    early_stopping: bool,
) -> UniquePtrMemoryRegion {
    rt::scoped!(
        UniquePtrMemoryRegion,
        result = make_unique::<vector<MemoryRegion, allocator<MemoryRegion>>, UniquePtrMemoryRegion>(vector::<
            MemoryRegion,
            allocator<MemoryRegion>,
        >::new())
    );
    // Create parser. If fp is provided, use its fd.
    // Note: we must not close the fd if it belongs to fp.
    let fd: i32 = if !fp.is_null() { fileno(fp) } else { -1 };
    rt::object!(parser = SignalSafeMapsParser::construct(fd, /* should_close_fd= */ fp.is_null()));
    if !SignalSafeMapsParser::is_valid(parser) {
        return UniquePtrMemoryRegion::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    loop {
        let mut region = SignalSafeMapsParser::next(parser);
        if !optional::<MemoryRegion>::to_bool_3(&raw const region) {
            break;
        }
        if <function_3<*const MemoryRegion>>::call(
            predicate,
            optional::<MemoryRegion>::deref_mut_memory_region(&raw mut region),
        ) {
            vector::<MemoryRegion, allocator<MemoryRegion>>::push_back_memory_region(
                result.arrow(),
                optional::<MemoryRegion>::deref_mut_memory_region(&raw mut region),
            );
            if early_stopping {
                break;
            }
        }
    }
    if !vector::<MemoryRegion, allocator<MemoryRegion>>::empty(result.arrow()) {
        return UniquePtrMemoryRegion::new_move(&raw mut result);
    }
    UniquePtrMemoryRegion::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn find_enclosing_mapping(target_start: usize, size: usize) -> MemoryRegion {
    rt::scoped!(
        UniquePtrMemoryRegion,
        result = {
            rt::temp!(t, function_3<*const MemoryRegion>);
            <function_3<*const MemoryRegion>>::construct_2::<FindEnclosingMappingClosure>(
                t.p(),
                FindEnclosingMappingClosure { target_start, size },
            );
            parse_proc_self_maps(std::ptr::null_mut::<IOFILE>(), t.live(), true)
        }
    );
    if result.to_bool() {
        *vector::<MemoryRegion, allocator<MemoryRegion>>::index_mut(result.deref(), 0)
    } else {
        MemoryRegion {
            start: 0,
            end: 0,
            raw_permissions: [0; 5],
            permissions: PagePermissions::NoAccess,
            offset: 0,
            dev: 0,
            inode: 0,
            pathname: [0; MemoryRegion::MAX_PATHNAME_SIZE],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindEnclosingMappingClosure {
    pub target_start: usize,
    pub size: usize,
}

impl FindEnclosingMappingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, region: *const MemoryRegion) -> bool {
        (*region).start <= (*this).target_start && (*this).target_start.wrapping_add((*this).size) < (*region).end
    }
}

rt::forward!(FindEnclosingMappingClosure as CallWithSeed<*const MemoryRegion, bool, 0, 0>: call(this: *const Self, region: *const MemoryRegion) -> bool = Self::call);

pub unsafe fn kernel_supports_remap_dont_unmap() -> bool {
    if KERNEL_SUPPORTS_REMAP_DONT_UNMAP_SUPPORTED_GUARD.begin() {
        *KERNEL_SUPPORTS_REMAP_DONT_UNMAP_SUPPORTED.p() = {
            rt::local!(buffer, utsname);
            check_eq!(uname(buffer), 0, c"uname(&buffer) == 0");
            let mut major: i32 = 0;
            let mut minor: i32 = 0;
            check_eq!(
                rt::sscanf(
                    &raw mut (*buffer).release as *const i8,
                    c"%d.%d".as_ptr(),
                    rt::va!(&raw mut major, &raw mut minor)
                ),
                2,
                c"sscanf(buffer.release, \"%d.%d\", &major, &minor) == 2"
            );
            // MREMAP_DONTUNMAP was added in Linux 5.7, but before Linux 5.13 it only
            // worked on private anonymous mappings, whereas remap_pages() needs it on
            // the file-backed mapping. On older kernels mremap() may fail or have
            // the wrong semantics.
            major > 5 || (major == 5 && minor >= 13)
        };
        KERNEL_SUPPORTS_REMAP_DONT_UNMAP_SUPPORTED_GUARD.end();
    }
    *KERNEL_SUPPORTS_REMAP_DONT_UNMAP_SUPPORTED.p()
}

pub static KERNEL_SUPPORTS_REMAP_DONT_UNMAP_SUPPORTED: rt::Global<bool> = rt::Global::zeroed();

pub static KERNEL_SUPPORTS_REMAP_DONT_UNMAP_SUPPORTED_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn get_shared_library_addresses(
    ret: *mut vector<SharedLibraryAddress, allocator<SharedLibraryAddress>>,
    fp: *mut IOFILE,
) {
    rt::scoped!(
        UniquePtrMemoryRegion,
        regions = {
            rt::temp!(t, function_3<*const MemoryRegion>);
            <function_3<*const MemoryRegion>>::construct_2::<GetSharedLibraryAddressesClosure>(
                t.p(),
                GetSharedLibraryAddressesClosure { _empty: 0 },
            );
            parse_proc_self_maps(fp, t.live(), false)
        }
    );
    if !regions.to_bool() {
        *ret = vector::<SharedLibraryAddress, allocator<SharedLibraryAddress>>::new();
        return;
    }
    *ret = vector::<SharedLibraryAddress, allocator<SharedLibraryAddress>>::new();
    let _result = rt::guard(ret);
    let range = regions.deref();
    for region in rt::each(
        vector::<MemoryRegion, allocator<MemoryRegion>>::begin_mut(range).__i,
        vector::<MemoryRegion, allocator<MemoryRegion>>::end_mut(range).__i,
    ) {
        let mut start = (*region).start;
        start = start.wrapping_sub((*region).offset);
        vector::<SharedLibraryAddress, allocator<SharedLibraryAddress>>::emplace_back_ref_2::<
            *const [i8; 128],
            usize,
            *const usize,
        >(ret, &raw const (*region).pathname, &raw mut start, &raw const (*region).end);
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSharedLibraryAddressesClosure {
    pub _empty: u8,
}

impl GetSharedLibraryAddressesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, region: *const MemoryRegion) -> bool {
        matches!((*region).permissions, PagePermissions::ReadExecute)
    }
}

rt::forward!(GetSharedLibraryAddressesClosure as CallWithSeed<*const MemoryRegion, bool, 0, 0>: call(this: *const Self, region: *const MemoryRegion) -> bool = Self::call);

impl OS {
    pub unsafe fn get_shared_library_addresses(
        ret: *mut vector<SharedLibraryAddress, allocator<SharedLibraryAddress>>,
    ) {
        get_shared_library_addresses(ret, std::ptr::null_mut::<IOFILE>());
    }

    /// Remaps already-mapped memory at |new_address| with |access| permissions.
    ///
    /// Both the source and target addresses must be page-aligned, and |size| must
    /// be a multiple of the system page size.  If there is already memory mapped
    /// at the target address, it is replaced by the new mapping.
    ///
    /// In addition, this is only meant to remap memory which is file-backed, and
    /// mapped from a file which is still accessible.
    ///
    /// Must not be called if |IsRemapPagesSupported()| return false.
    /// Returns true for success.
    pub unsafe fn remap_pages(
        address: *const rt::c_void,
        size: usize,
        new_address: *mut rt::c_void,
        access: MemoryPermission,
    ) -> bool {
        let address_addr = address as usize;
        let protection = get_protection_from_memory_permission(access);
        if kernel_supports_remap_dont_unmap() {
            let result = mremap(address as *mut rt::c_void, size, size, 1 | 2 | 4, new_address);
            if result != usize::MAX as *mut rt::c_void {
                let _cmp = cmp_eq_impl_void(result, new_address);
                rt::check!(_cmp, v8_fatal, c"result == new_address");
                check_eq!(0, mprotect(new_address, size, protection), c"0 == mprotect(new_address, size, protection)");
                // If a remap faultily involves an anonymous mapping, the source will have
                // been zero'd. Short sanity check in non-debug mode.
                check_eq!(
                    0,
                    rt::memcmp(address, new_address, size_of::<usize>()),
                    c"0 == memcmp(address, new_address, sizeof(uint64_t))"
                );
                // Long-form sanity check in debug mode.
                return true;
            }
        }
        // Fallback to reading /proc/self/maps if mremap approach fails.
        let mut enclosing_region = find_enclosing_mapping(address_addr, size);
        // Not found.
        if enclosing_region.start == 0 {
            return false;
        }
        // Anonymous mapping?
        if rt::strlen(&raw mut enclosing_region.pathname as *const i8) == 0 {
            return false;
        }
        // Since the file is already in use for executable code, this is most likely
        // to fail due to sandboxing, e.g. if open() is blocked outright.
        //
        // In Chromium on Android, the sandbox allows openat() but prohibits
        // open(). However, the libc uses openat() in its open() wrapper, and the
        // SELinux restrictions allow us to read from the path we want to look at,
        // so we are in the clear.
        let fd = open64(&raw mut enclosing_region.pathname as *const i8, 0);
        if fd == -1 {
            return false;
        }
        // Now we have a file descriptor to the same path the data we want to remap
        // comes from. But... is it the *same* file? This is not guaranteed (e.g. in
        // case of updates), so to avoid hard-to-track bugs, check that the
        // underlying file is the same using the device number and the inode. Inodes
        // are not unique across filesystems, and can be reused. The check works
        // here though, since we have the problems:
        // - Inode uniqueness: check device numbers.
        // - Inode reuse: the initial file is still open, since we are running code
        //   from it. So its inode cannot have been reused.
        rt::local!(stat_buf, stat);
        if fstat(fd, stat_buf) != 0 {
            close(fd);
            return false;
        }
        // Not the same file.
        if (*stat_buf).st_dev != enclosing_region.dev || (*stat_buf).st_ino != enclosing_region.inode {
            close(fd);
            return false;
        }
        let offset_in_mapping = address_addr.wrapping_sub(enclosing_region.start);
        let offset_in_file = enclosing_region.offset.wrapping_add(offset_in_mapping);
        let mapped_address = mmap(new_address, size, protection, 0x10 | 2, fd, offset_in_file as isize);
        // mmap() keeps the file open.
        close(fd);
        if mapped_address != new_address {
            // Should not happen, MAP_FIXED should always map where we want.
            unreachable!();
        }
        true
    }
}

impl SignalSafeMapsParser {
    pub unsafe fn construct(this: *mut Self, fd: i32, should_close_fd: bool) {
        (*this).fd = if fd >= 0 { fd } else { open64(c"/proc/self/maps".as_ptr(), 0) };
        (*this).should_close_fd = if fd >= 0 { should_close_fd } else { true };
        (*this).buffer_pos = 0;
        (*this).buffer_end = 0;
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).should_close_fd && (*this).fd >= 0 {
            close((*this).fd);
        }
    }

    /// Reads the next line and extracts the MemoryRegion from it.
    /// Returns a MemoryRegion on success, or std::nullopt on EOF or error.
    pub unsafe fn next(this: *mut Self) -> optional<MemoryRegion> {
        check!(Self::is_valid(this), c"IsValid()");
        // The maps file consists of the following kind of lines:
        // 55ac243aa000-55ac243ac000 r--p 00000000 fe:01 31594735 /usr/bin/foo

        rt::local!(entry, MemoryRegion);
        let mut delim: i8 = 0;
        if !Self::read_hex(this, &raw mut (*entry).start, &raw mut delim) {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if delim as u8 != b'-' {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if !Self::read_hex(this, &raw mut (*entry).end, &raw mut delim) {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if delim as u8 != b' ' {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        for i in 0..4i32 {
            if !Self::read_char(this, (&raw mut (*entry).raw_permissions as *mut i8).offset(i as isize)) {
                return {
                    rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                    *v
                };
            }
        }
        (*entry).raw_permissions[4] = 0;
        (*entry).permissions = PagePermissions::NoAccess;
        if (*entry).raw_permissions[0] as u8 == b'r' {
            bitor_assign(&raw mut (*entry).permissions, PagePermissions::Read);
        }
        if (*entry).raw_permissions[1] as u8 == b'w' {
            bitor_assign(&raw mut (*entry).permissions, PagePermissions::Write);
        }
        if (*entry).raw_permissions[2] as u8 == b'x' {
            bitor_assign(&raw mut (*entry).permissions, PagePermissions::Execute);
        }
        let mut c: i8 = 0;
        if !Self::read_char(this, &raw mut c) {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if c as u8 != b' ' {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if !Self::read_hex(this, &raw mut (*entry).offset, &raw mut delim) {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if delim as u8 != b' ' {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        let mut major: usize = 0;
        let mut minor: usize = 0;
        if !Self::read_hex(this, &raw mut major, &raw mut delim) {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if delim as u8 != b':' {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if !Self::read_hex(this, &raw mut minor, &raw mut delim) {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        if delim as u8 != b' ' {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        (*entry).dev = gnu_dev_makedev(major as u32, minor as u32);
        let mut inode: usize = 0;
        if !Self::read_decimal(this, &raw mut inode, &raw mut delim) {
            return {
                rt::local!(v = optional::<MemoryRegion>::construct_from_nullopt_t(NULLOPT));
                *v
            };
        }
        (*entry).inode = inode;
        // Skip spaces.
        while delim as u8 == b' ' {
            if !Self::read_char(this, &raw mut delim) {
                break;
            }
        }
        // delim is now the first char of the pathname or newline.
        let mut current_char = delim;
        let mut path_len: usize = 0;
        while current_char as u8 != b'\n' {
            if path_len < MemoryRegion::MAX_PATHNAME_SIZE - 1 {
                let v = path_len;
                path_len += 1;
                *(&raw mut (*entry).pathname as *mut i8).add(v) = current_char;
            }
            if !Self::read_char(this, &raw mut current_char) {
                break;
            }
        }
        *(&raw mut (*entry).pathname as *mut i8).add(path_len) = 0;
        {
            rt::local!(v = optional::<MemoryRegion>::construct_from_memory_region(entry));
            *v
        }
    }

    pub unsafe fn read_char(this: *mut Self, out: *mut i8) -> bool {
        if (*this).buffer_pos >= (*this).buffer_end {
            (*this).buffer_pos = 0;
            let bytes = read((*this).fd, &raw mut (*this).buffer as *mut rt::c_void, Self::BUFFER_SIZE);
            if bytes <= 0 {
                return false;
            }
            (*this).buffer_end = bytes;
        }
        let v = (*this).buffer_pos;
        (*this).buffer_pos = v.wrapping_add(1);
        *out = *(&raw mut (*this).buffer as *mut i8).offset(v);
        true
    }

    pub unsafe fn read_hex(this: *mut Self, out_val: *mut usize, out_delim: *mut i8) -> bool {
        *out_val = 0;
        loop {
            let mut c: i8 = 0;
            if !Self::read_char(this, &raw mut c) {
                return false;
            }
            if c >= b'0' as i8 && c <= b'9' as i8 {
                *out_val = (*out_val << 4) | (c as i32 - b'0' as i32) as usize;
            } else if c >= b'a' as i8 && c <= b'f' as i8 {
                *out_val = (*out_val << 4) | (c as i32 - b'a' as i32 + 10) as usize;
            } else if c >= b'A' as i8 && c <= b'F' as i8 {
                *out_val = (*out_val << 4) | (c as i32 - b'A' as i32 + 10) as usize;
            } else {
                *out_delim = c;
                return true;
            }
        }
    }

    pub unsafe fn read_decimal(this: *mut Self, out_val: *mut usize, out_delim: *mut i8) -> bool {
        *out_val = 0;
        loop {
            let mut c: i8 = 0;
            if !Self::read_char(this, &raw mut c) {
                return false;
            }
            if c >= b'0' as i8 && c <= b'9' as i8 {
                *out_val = (*out_val).wrapping_mul(10).wrapping_add((c as i32 - b'0' as i32) as usize);
            } else {
                *out_delim = c;
                return true;
            }
        }
    }
}

impl OS {
    // Returns the address untag mask for the current process (~0ULL if disabled).

    pub unsafe fn get_address_untag_mask() -> usize {
        let mut untag_mask: usize = !0;
        if syscall_2(158, 0x4001, &raw mut untag_mask) == 0 {
            return untag_mask;
        }
        !0
    }
}
