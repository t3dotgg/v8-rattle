// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/assembler-tester.h

use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::src::base::logging::{check, cmp_ge_impl_i32, fatal, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::codegen::assembler::{AssemblerBuffer, external_assembler_buffer};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::common::code_memory_access::RwxMemoryWriteScopeForTesting;
use crate::src::common::globals::MAX_INT;
use crate::src::utils::allocation::{
    JitPermission, VirtualMemory, allocate_page_size, get_platform_page_allocator, set_permissions_void,
};
use crate::test_::unittests::copies::lib::memory::make_unique_0_testing_assembler_buffer;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingAssemblerBuffer {
    pub base: AssemblerBuffer,
    pub reservation: VirtualMemory,
    pub protection_reconfiguration_is_allowed: bool,
}

impl TestingAssemblerBuffer {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        requested: usize,
        address: *mut rt::c_void,
        jit_permission: JitPermission,
    ) {
        *(this as *mut AssemblerBuffer) = AssemblerBuffer::new();
        (*this).base.vptr = rt::table!(TESTING_ASSEMBLER_BUFFER_VTABLE);
        VirtualMemory::construct(&raw mut (*this).reservation);
        (*this).protection_reconfiguration_is_allowed = true;
        let page_size = allocate_page_size();
        let alloc_size = round_up_usize(requested, page_size as isize);
        let _cmp = cmp_ge_impl_i32::<usize>(MAX_INT, alloc_size);
        rt::check!(_cmp, v8_fatal, c"kMaxInt >= alloc_size");
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_with_page_allocator(
                t.p(),
                get_platform_page_allocator(),
                alloc_size,
                PageAllocatorAllocationHint::new().with_address(address),
                page_size,
                if matches!(jit_permission, JitPermission::NoJit) {
                    PageAllocatorPermission::NoAccess
                } else {
                    PageAllocatorPermission::NoAccessWillJitLater
                },
            );
            VirtualMemory::assign_move(&raw mut (*this).reservation, t.live());
        }
        check!(VirtualMemory::is_reserved(&raw const (*this).reservation), c"reservation_.IsReserved()");
        Self::make_writable(this);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TestingAssemblerBufferVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TESTING_ASSEMBLER_BUFFER_VTABLE);
        VirtualMemory::free(&raw mut (*this).reservation);
        VirtualMemory::destroy(&raw mut (*this).reservation);
        AssemblerBuffer::destroy(this as *mut AssemblerBuffer);
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut u8 {
        VirtualMemory::address(&raw const (*this).reservation) as *mut u8
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { VirtualMemory::size(&raw const (*this).reservation) as i32 }

    #[inline]
    pub unsafe fn grow(this: *mut Self, new_size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        fatal!(c"Cannot grow TestingAssemblerBuffer")
    }

    #[inline]
    pub unsafe fn create_view(this: *const Self) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        external_assembler_buffer(Self::start(this) as *mut rt::c_void, Self::size(this))
    }

    #[inline]
    pub unsafe fn make_executable(this: *mut Self) {
        // Flush the instruction cache as part of making the buffer executable.
        // Note: we do this before setting permissions to ReadExecute because on
        // some older ARM kernels there is a bug which causes an access error on
        // cache flush instructions to trigger access error on non-writable memory.
        // See https://bugs.chromium.org/p/v8/issues/detail?id=8157
        flush_instruction_cache_void(Self::start(this) as *mut rt::c_void, Self::size(this) as usize);
        if (*this).protection_reconfiguration_is_allowed {
            let result = set_permissions_void(
                get_platform_page_allocator(),
                Self::start(this) as *mut rt::c_void,
                Self::size(this) as usize,
                PageAllocatorPermission::ReadExecute,
            );
            check!(result, c"result");
        }
    }

    #[inline]
    pub unsafe fn make_writable(this: *mut Self) {
        if (*this).protection_reconfiguration_is_allowed {
            let result = set_permissions_void(
                get_platform_page_allocator(),
                Self::start(this) as *mut rt::c_void,
                Self::size(this) as usize,
                PageAllocatorPermission::ReadWrite,
            );
            check!(result, c"result");
        }
    }

    #[inline]
    pub unsafe fn make_writable_and_executable(this: *mut Self) {
        let result = set_permissions_void(
            get_platform_page_allocator(),
            Self::start(this) as *mut rt::c_void,
            Self::size(this) as usize,
            PageAllocatorPermission::ReadWriteExecute,
        );
        check!(result, c"result");
        // Once buffer protection is set to RWX it might not be allowed to be
        // changed anymore.
        (*this).protection_reconfiguration_is_allowed =
            !false && !false && (*this).protection_reconfiguration_is_allowed;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingAssemblerBufferVtable {
    pub destroy: unsafe fn(*mut TestingAssemblerBuffer),
    pub delete: unsafe fn(*mut TestingAssemblerBuffer),
    pub start: unsafe fn(*const TestingAssemblerBuffer) -> *mut u8,
    pub size: unsafe fn(*const TestingAssemblerBuffer) -> i32,
    pub grow:
        unsafe fn(*mut TestingAssemblerBuffer, i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
}

pub static TESTING_ASSEMBLER_BUFFER_VTABLE: rt::Const<(rt::VTable<TestingAssemblerBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestingAssemblerBufferVtable {
            destroy: TestingAssemblerBuffer::destroy,
            delete: |p0| unsafe {
                TestingAssemblerBuffer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            start: TestingAssemblerBuffer::start,
            size: TestingAssemblerBuffer::size,
            grow: TestingAssemblerBuffer::grow,
        },
    },));

rt::forward!(TestingAssemblerBuffer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// This scope class is mostly necesasry for arm64 tests running on Apple Silicon
/// (M1) which prohibits reconfiguration of page permissions for RWX pages.
/// Instead of altering the page permissions one must flip the X-W state by
/// calling pthread_jit_write_protect_np() function.
/// See RwxMemoryWriteScope for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBufferWriteScope {
    pub rwx_write_scope: RwxMemoryWriteScopeForTesting,
    pub buffer: *mut TestingAssemblerBuffer,
}

impl AssemblerBufferWriteScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, buffer: *mut TestingAssemblerBuffer) {
        RwxMemoryWriteScopeForTesting::construct(&raw mut (*this).rwx_write_scope);
        (*this).buffer = buffer;
        TestingAssemblerBuffer::make_writable((*this).buffer);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestingAssemblerBuffer::make_executable((*this).buffer);
        RwxMemoryWriteScopeForTesting::destroy(&raw mut (*this).rwx_write_scope);
    }
}

impl rt::Destroy for AssemblerBufferWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerBufferWriteScope) { AssemblerBufferWriteScope::destroy(this) }
}

#[inline]
pub unsafe fn allocate_assembler_buffer(
    requested: usize,
    address: *mut rt::c_void,
    jit_permission: JitPermission,
) -> unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>> {
    make_unique_0_testing_assembler_buffer(requested, address, jit_permission)
}
