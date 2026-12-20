// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-linux.cc, src/base/platform/platform-linux.h

use crate::imports::{
    __errno_location, close, fclose, fileno, fopen, mmap, mprotect, mremap, open64_a3272, strerror, syscall_3e46a,
    sysconf, uname,
};
use crate::include::v8_platform::{PagePermissions, op_or_assign, page_permissions};
use crate::lib::__functional::function::__Cr_function_fn_90b4d;
use crate::lib::__memory::unique_ptr::{make_unique_vector_MemoryRegion_0, unique_ptr_vector_MemoryRegion};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{optional_MemoryRange, optional_MemoryRegion};
use crate::lib::__vector::vector::{vector_MemoryRegion, vector_SharedLibraryAddress};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::lib::x86_64_linux_gnu::sys::stat::fstat;
use crate::lib::x86_64_linux_gnu::sys::sysmacros::gnu_dev_makedev;
use crate::lib::x86_64_linux_gnu::sys::utsname::utsname;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_void_ptr_void_ptr, V8_Fatal};
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::base::platform::platform::{OS, OS_MemoryPermission, OS_MemoryRange};
use crate::src::base::platform::platform_posix::GetProtectionFromMemoryPermission;
use crate::src::base::platform::platform_posix_time::PosixDefaultTimezoneCache;
use crate::src::base::timezone_cache::TimezoneCache;

impl OS {
    pub unsafe fn CreateTimezoneCache() -> *mut TimezoneCache {
        &raw mut (*rt::new_at(
            rt::operator_new(size_of::<PosixDefaultTimezoneCache>()) as *mut PosixDefaultTimezoneCache,
            PosixDefaultTimezoneCache::new(),
        ))
        .base
        .base
    }

    pub unsafe fn SignalCodeMovingGC() {
        // Support for ll_prof.py.
        //
        // The Linux profiler built into the kernel logs all mmap's with
        // PROT_EXEC so that analysis tools can properly attribute ticks. We
        // do a mmap with a name known by ll_prof.py and immediately munmap
        // it. This injects a GC marker into the stream of events generated
        // by the kernel and allows us to synchronize V8 code log and the
        // kernel log.
        let size = sysconf(_SC_PAGESIZE as i32);
        let f = fopen(Self::GetGCFakeMMapFile(), c"w+".as_ptr());
        if f.is_null() {
            V8_Fatal(
                c"Failed to open %s: %s".as_ptr(),
                rt::va!(Self::GetGCFakeMMapFile(), strerror(*__errno_location())),
            );
        }
        let addr = mmap(Self::GetRandomMmapAddr(), size as usize, 1 | 4, 2, fileno(f), 0);
        Self::Free(addr, size as usize);
        fclose(f);
    }

    pub unsafe fn AdjustSchedulingParams() {}

    pub unsafe fn RemapShared(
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

    pub unsafe fn GetFirstFreeMemoryRangeWithin(
        boundary_start: usize,
        boundary_end: usize,
        minimum_size: usize,
        alignment: usize,
    ) -> optional_MemoryRange {
        let mut result = optional_MemoryRange::new();
        rt::large!(parser, SignalSafeMapsParser);
        SignalSafeMapsParser::ctor(parser, -1, true);
        let _parser = rt::guard(parser);
        if !SignalSafeMapsParser::IsValid(parser) {
            return optional_MemoryRange::new();
        }
        // Search for the gaps between existing virtual memory (vm) areas. If the gap
        // contains enough space for the requested-size range that is within the
        // boundary, push the overlapped memory range to the vector.
        let mut gap_start: usize = 0;
        // This loop will terminate once the scanning hits an EOF or reaches the gap
        // at the higher address to the end of boundary.
        loop {
            let mut entry = SignalSafeMapsParser::Next(parser);
            if !optional_MemoryRegion::to_bool(&raw const entry) {
                break;
            }
            // Visit the gap at the lower address to this vm.
            let gap_end = (*optional_MemoryRegion::op_arrow(&raw mut entry)).start;
            // Skip the gaps at the lower address to the start of boundary.
            if gap_end > boundary_start {
                // The available area is the overlap of the gap and boundary. Push
                // the overlapped memory range to the vector if there is enough space.
                let overlap_start = RoundUp_usize(gap_start.max(boundary_start), alignment as isize);
                let overlap_end = RoundDown_usize(gap_end.min(boundary_end), alignment as isize);
                if overlap_start < overlap_end && overlap_end.wrapping_sub(overlap_start) >= minimum_size {
                    optional_MemoryRange::op_assign_MemoryRange_0(
                        &raw mut result,
                        OS_MemoryRange { start: overlap_start, end: overlap_end },
                    );
                    break;
                }
            }
            // Continue to visit the next gap.
            gap_start = (*optional_MemoryRegion::op_arrow(&raw mut entry)).end;
            if gap_start >= boundary_end {
                break;
            }
        }
        result
    }
}

// Parses /proc/self/maps.
pub unsafe fn ParseProcSelfMaps(
    fp: *mut _IO_FILE,
    predicate: *mut __Cr_function_fn_90b4d,
    early_stopping: bool,
) -> unique_ptr_vector_MemoryRegion {
    let mut result = make_unique_vector_MemoryRegion_0();
    let _result = rt::guard(&raw mut result);
    // Create parser. If fp is provided, use its fd.
    // Note: we must not close the fd if it belongs to fp.
    let fd: i32 = if !fp.is_null() { fileno(fp) } else { -1 };
    rt::large!(parser, SignalSafeMapsParser);
    SignalSafeMapsParser::ctor(parser, fd, fp.is_null());
    let _parser = rt::guard(parser);
    if !SignalSafeMapsParser::IsValid(parser) {
        return unique_ptr_vector_MemoryRegion::new_06bd(std::ptr::null_mut::<rt::c_void>());
    }
    loop {
        let mut region = SignalSafeMapsParser::Next(parser);
        if !optional_MemoryRegion::to_bool(&raw const region) {
            break;
        }
        if __Cr_function_fn_90b4d::call(predicate, optional_MemoryRegion::op_deref(&raw mut region)) {
            vector_MemoryRegion::push_back(result.op_arrow(), optional_MemoryRegion::op_deref(&raw mut region));
            if early_stopping {
                break;
            }
        }
    }
    if !vector_MemoryRegion::empty(result.op_arrow()) {
        return unique_ptr_vector_MemoryRegion::new(&raw mut result);
    }
    unique_ptr_vector_MemoryRegion::new_06bd(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn FindEnclosingMapping(target_start: usize, size: usize) -> MemoryRegion {
    let mut result: unique_ptr_vector_MemoryRegion = {
        rt::large_temp!(t_1, __Cr_function_fn_90b4d);
        __Cr_function_fn_90b4d::__Cr_ctor_Lambda_void_Lambda_647_a0c73(
            t_1.p(),
            FindEnclosingMapping_Lambda { target_start, size },
        );
        ParseProcSelfMaps(std::ptr::null_mut::<_IO_FILE>(), t_1.live(), true)
    };
    let _result = rt::guard(&raw mut result);
    if result.to_bool() {
        *vector_MemoryRegion::op_index(result.op_deref_vector_MemoryRegion_ptr_0(), 0)
    } else {
        MemoryRegion {
            start: 0,
            end: 0,
            raw_permissions: [0; 5],
            permissions: 0,
            offset: 0,
            dev: 0,
            inode: 0,
            pathname: [0; 128],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindEnclosingMapping_Lambda {
    pub target_start: usize,
    pub size: usize,
}

impl FindEnclosingMapping_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, region: *const MemoryRegion) -> bool {
        (*region).start <= (*this).target_start && (*this).target_start.wrapping_add((*this).size) < (*region).end
    }
}

pub unsafe fn KernelSupportsRemapDontUnmap() -> bool {
    if KernelSupportsRemapDontUnmap_supported_guard.begin() {
        *KernelSupportsRemapDontUnmap_supported.p() =
            KernelSupportsRemapDontUnmap_Lambda::call(&KernelSupportsRemapDontUnmap_Lambda { _empty: 0 });
        KernelSupportsRemapDontUnmap_supported_guard.end();
    }
    *KernelSupportsRemapDontUnmap_supported.p()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KernelSupportsRemapDontUnmap_Lambda {
    pub _empty: u8,
}

pub static KernelSupportsRemapDontUnmap_supported: rt::Global<bool> = rt::Global::zeroed();

pub static KernelSupportsRemapDontUnmap_supported_guard: rt::StaticGuard = rt::StaticGuard::new();

impl KernelSupportsRemapDontUnmap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        rt::large!(buffer, utsname);
        let _cmp = CmpEQImpl_i32_i32(uname(buffer), 0);
        rt::check!(_cmp, V8_Fatal, c"uname(&buffer) == 0");
        let mut major: i32 = 0;
        let mut minor: i32 = 0;
        let _cmp = CmpEQImpl_i32_i32(
            rt::sscanf(
                &raw mut (*buffer).release as *const i8,
                c"%d.%d".as_ptr(),
                rt::va!(&raw mut major, &raw mut minor),
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"sscanf(buffer.release, \"%d.%d\", &major, &minor) == 2");
        // MREMAP_DONTUNMAP was added in Linux 5.7, but before Linux 5.13 it only
        // worked on private anonymous mappings, whereas RemapPages() needs it on
        // the file-backed mapping. On older kernels mremap() may fail or have
        // the wrong semantics.
        major > 5 || (major == 5 && minor >= 13)
    }
}

// static
pub unsafe fn GetSharedLibraryAddresses(ret: *mut vector_SharedLibraryAddress, fp: *mut _IO_FILE) {
    let mut regions: unique_ptr_vector_MemoryRegion = {
        rt::large_temp!(t_1, __Cr_function_fn_90b4d);
        __Cr_function_fn_90b4d::__Cr_ctor_Lambda_void_Lambda_647_1ccdb(
            t_1.p(),
            GetSharedLibraryAddresses_Lambda { _empty: 0 },
        );
        ParseProcSelfMaps(fp, t_1.live(), false)
    };
    let _regions = rt::guard(&raw mut regions);
    if !regions.to_bool() {
        *ret = vector_SharedLibraryAddress::new();
        return;
    }
    *ret = vector_SharedLibraryAddress::new();
    let _result = rt::guard(ret);
    let range_1: *mut vector_MemoryRegion = regions.op_deref_vector_MemoryRegion_ptr_0();
    for region in rt::each(vector_MemoryRegion::begin(range_1).__i_, vector_MemoryRegion::end(range_1).__i_) {
        let mut start = (*region).start;
        start = start.wrapping_sub((*region).offset);
        vector_SharedLibraryAddress::emplace_back_i8_array_ref_usize_ref_usize_ref(
            ret,
            &raw const (*region).pathname,
            &raw mut start,
            &raw const (*region).end,
        );
    }
    _result.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSharedLibraryAddresses_Lambda {
    pub _empty: u8,
}

impl GetSharedLibraryAddresses_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, region: *const MemoryRegion) -> bool {
        (*region).permissions == page_permissions::kReadExecute
    }
}

impl OS {
    // static
    pub unsafe fn GetSharedLibraryAddresses(ret: *mut vector_SharedLibraryAddress) {
        GetSharedLibraryAddresses(ret, std::ptr::null_mut::<_IO_FILE>());
    }

    // static
    pub unsafe fn RemapPages(
        address: *const rt::c_void,
        size: usize,
        new_address: *mut rt::c_void,
        access: OS_MemoryPermission,
    ) -> bool {
        let address_addr = address as usize;
        let protection = GetProtectionFromMemoryPermission(access);
        if KernelSupportsRemapDontUnmap() {
            let result = mremap(address as *mut rt::c_void, size, size, 1 | 2 | 4, new_address);
            if result != usize::MAX as *mut rt::c_void {
                let _cmp = CmpEQImpl_void_ptr_void_ptr(result, new_address);
                rt::check!(_cmp, V8_Fatal, c"result == new_address");
                let _cmp = CmpEQImpl_i32_i32(0, mprotect(new_address, size, protection));
                rt::check!(_cmp, V8_Fatal, c"0 == mprotect(new_address, size, protection)");
                let _cmp = CmpEQImpl_i32_i32(0, rt::memcmp(address, new_address, size_of::<usize>()));
                rt::check!(_cmp, V8_Fatal, c"0 == memcmp(address, new_address, sizeof(uint64_t))");
                return true;
            }
        }
        // Fallback to reading /proc/self/maps if mremap approach fails.
        let mut enclosing_region = FindEnclosingMapping(address_addr, size);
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
        let fd = open64_a3272(&raw mut enclosing_region.pathname as *const i8, 0);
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
        rt::large!(stat_buf, stat);
        if fstat(fd, stat_buf) != 0 {
            close(fd);
            return false;
        }
        // Not the same file.
        if (*stat_buf).st_dev != enclosing_region.dev || (*stat_buf).st_ino != enclosing_region.inode {
            close(fd);
            return false;
        }
        let offset_in_mapping: usize = address_addr.wrapping_sub(enclosing_region.start);
        let offset_in_file: usize = enclosing_region.offset.wrapping_add(offset_in_mapping);
        let mapped_address = mmap(new_address, size, protection, 0x10 | 2, fd, offset_in_file as isize);
        // mmap() keeps the file open.
        close(fd);
        if mapped_address != new_address {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        true
    }
}

impl SignalSafeMapsParser {
    pub unsafe fn ctor(this: *mut Self, fd: i32, should_close_fd: bool) {
        (*this).fd_ = if fd >= 0 { fd } else { open64_a3272(c"/proc/self/maps".as_ptr(), 0) };
        (*this).should_close_fd_ = if fd >= 0 { should_close_fd } else { true };
        (*this).buffer_pos_ = 0;
        (*this).buffer_end_ = 0;
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).should_close_fd_ && (*this).fd_ >= 0 {
            close((*this).fd_);
        }
    }

    pub unsafe fn Next(this: *mut Self) -> optional_MemoryRegion {
        rt::check!(Self::IsValid(this), V8_Fatal, c"IsValid()");
        rt::large!(entry, MemoryRegion);
        let mut delim: i8 = 0;
        if !Self::ReadHex(this, &raw mut (*entry).start, &raw mut delim) {
            return {
                rt::large!(v_1, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_1, nullopt);
                *v_1
            };
        }
        if delim as u8 != b'-' {
            return {
                rt::large!(v_2, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_2, nullopt);
                *v_2
            };
        }
        if !Self::ReadHex(this, &raw mut (*entry).end, &raw mut delim) {
            return {
                rt::large!(v_3, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_3, nullopt);
                *v_3
            };
        }
        if delim as u8 != b' ' {
            return {
                rt::large!(v_4, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_4, nullopt);
                *v_4
            };
        }
        for i in 0..4i32 {
            if !Self::ReadChar(this, (&raw mut (*entry).raw_permissions as *mut i8).offset(i as isize)) {
                return {
                    rt::large!(v_5, optional_MemoryRegion);
                    optional_MemoryRegion::ctor(v_5, nullopt);
                    *v_5
                };
            }
        }
        (*entry).raw_permissions[4] = 0;
        (*entry).permissions = page_permissions::kNoAccess;
        if (*entry).raw_permissions[0] as u8 == b'r' {
            op_or_assign(&raw mut (*entry).permissions, page_permissions::kRead);
        }
        if (*entry).raw_permissions[1] as u8 == b'w' {
            op_or_assign(&raw mut (*entry).permissions, page_permissions::kWrite);
        }
        if (*entry).raw_permissions[2] as u8 == b'x' {
            op_or_assign(&raw mut (*entry).permissions, page_permissions::kExecute);
        }
        let mut c: i8 = 0;
        if !Self::ReadChar(this, &raw mut c) {
            return {
                rt::large!(v_6, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_6, nullopt);
                *v_6
            };
        }
        if c as u8 != b' ' {
            return {
                rt::large!(v_7, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_7, nullopt);
                *v_7
            };
        }
        if !Self::ReadHex(this, &raw mut (*entry).offset, &raw mut delim) {
            return {
                rt::large!(v_8, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_8, nullopt);
                *v_8
            };
        }
        if delim as u8 != b' ' {
            return {
                rt::large!(v_9, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_9, nullopt);
                *v_9
            };
        }
        let mut major: usize = 0;
        let mut minor: usize = 0;
        if !Self::ReadHex(this, &raw mut major, &raw mut delim) {
            return {
                rt::large!(v_10, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_10, nullopt);
                *v_10
            };
        }
        if delim as u8 != b':' {
            return {
                rt::large!(v_11, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_11, nullopt);
                *v_11
            };
        }
        if !Self::ReadHex(this, &raw mut minor, &raw mut delim) {
            return {
                rt::large!(v_12, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_12, nullopt);
                *v_12
            };
        }
        if delim as u8 != b' ' {
            return {
                rt::large!(v_13, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_13, nullopt);
                *v_13
            };
        }
        (*entry).dev = gnu_dev_makedev(major as u32, minor as u32);
        let mut inode: usize = 0;
        if !Self::ReadDecimal(this, &raw mut inode, &raw mut delim) {
            return {
                rt::large!(v_14, optional_MemoryRegion);
                optional_MemoryRegion::ctor(v_14, nullopt);
                *v_14
            };
        }
        (*entry).inode = inode;
        // Skip spaces.
        while delim as u8 == b' ' {
            if !Self::ReadChar(this, &raw mut delim) {
                break;
            }
        }
        // delim is now the first char of the pathname or newline.
        let mut current_char = delim;
        let mut path_len: usize = 0;
        while current_char as u8 != b'\n' {
            if path_len < MemoryRegion::kMaxPathnameSize - 1 {
                let v_15 = path_len;
                path_len = v_15.wrapping_add(1);
                *(&raw mut (*entry).pathname as *mut i8).add(v_15) = current_char;
            }
            if !Self::ReadChar(this, &raw mut current_char) {
                break;
            }
        }
        *(&raw mut (*entry).pathname as *mut i8).add(path_len) = 0;
        {
            rt::large!(v_16, optional_MemoryRegion);
            optional_MemoryRegion::ctor_MemoryRegion_0(v_16, entry);
            *v_16
        }
    }

    pub unsafe fn ReadChar(this: *mut Self, out: *mut i8) -> bool {
        if (*this).buffer_pos_ >= (*this).buffer_end_ {
            (*this).buffer_pos_ = 0;
            let bytes = read((*this).fd_, &raw mut (*this).buffer_ as *mut rt::c_void, Self::kBufferSize);
            if bytes <= 0 {
                return false;
            }
            (*this).buffer_end_ = bytes;
        }
        let v_1 = (*this).buffer_pos_;
        (*this).buffer_pos_ = v_1.wrapping_add(1);
        *out = *(&raw mut (*this).buffer_ as *mut i8).offset(v_1);
        true
    }

    pub unsafe fn ReadHex(this: *mut Self, out_val: *mut usize, out_delim: *mut i8) -> bool {
        *out_val = 0;
        loop {
            let mut c: i8 = 0;
            if !Self::ReadChar(this, &raw mut c) {
                return false;
            }
            if c >= b'0' as i8 && c <= b'9' as i8 {
                *out_val = (*out_val << 4) | (c as i32).wrapping_sub(b'0' as i32) as usize;
            } else if c >= b'a' as i8 && c <= b'f' as i8 {
                *out_val = (*out_val << 4) | (c as i32).wrapping_sub(b'a' as i32).wrapping_add(10) as usize;
            } else if c >= b'A' as i8 && c <= b'F' as i8 {
                *out_val = (*out_val << 4) | (c as i32).wrapping_sub(b'A' as i32).wrapping_add(10) as usize;
            } else {
                *out_delim = c;
                return true;
            }
        }
    }

    pub unsafe fn ReadDecimal(this: *mut Self, out_val: *mut usize, out_delim: *mut i8) -> bool {
        *out_val = 0;
        loop {
            let mut c: i8 = 0;
            if !Self::ReadChar(this, &raw mut c) {
                return false;
            }
            if c >= b'0' as i8 && c <= b'9' as i8 {
                *out_val = (*out_val).wrapping_mul(10).wrapping_add((c as i32).wrapping_sub(b'0' as i32) as usize);
            } else {
                *out_delim = c;
                return true;
            }
        }
    }
}

impl OS {
    // static
    pub unsafe fn GetAddressUntagMask() -> usize {
        let mut untag_mask: usize = !0;
        if syscall_3e46a(158, 0x4001, &raw mut untag_mask) == 0 {
            return untag_mask;
        }
        !0
    }
}

// Represents a memory region, as parsed from /proc/PID/maps.
// Visible for testing.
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
    pub pathname: [i8; 128],
}

impl MemoryRegion {
    pub const kMaxPathnameSize: usize = 128;
}

// A /proc/self/maps parser that is safe to use in signal handlers.
// It uses only async-signal-safe functions (open, read, close).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSafeMapsParser {
    pub fd_: i32,
    pub should_close_fd_: bool,
    pub buffer_: [i8; 1024],
    pub buffer_pos_: isize,
    pub buffer_end_: isize,
}

impl rt::Destroy for SignalSafeMapsParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut SignalSafeMapsParser) { SignalSafeMapsParser::dtor(this) }
}

impl SignalSafeMapsParser {
    // Returns true if the file was successfully opened.
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool { (*this).fd_ >= 0 }

    pub const kBufferSize: usize = 1024;
}
