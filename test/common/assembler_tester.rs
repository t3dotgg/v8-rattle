// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/assembler-tester.h

use std::ptr;
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::{check, cmp_ge_impl_i32, fatal, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::codegen::assembler::{AssemblerBuffer, external_assembler_buffer};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::common::code_memory_access::RwxMemoryWriteScopeForTesting;
use crate::src::common::globals::MAX_INT;
use crate::src::utils::allocation::{
    JitPermission, VirtualMemory, allocate_page_size, get_platform_page_allocator, set_permissions_void,
};
use crate::test_::unittests::copies::lib::memory::make_unique_testing_assembler_buffer;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingAssemblerBuffer {
    pub base: AssemblerBuffer,
    pub reservation: VirtualMemory,
    pub protection_reconfiguration_is_allowed: bool,
}

rt::derives!(TestingAssemblerBuffer, base: AssemblerBuffer);

impl TestingAssemblerBuffer {
    #[inline]
    pub unsafe fn construct(&self, requested: usize, address: Ptr<rt::c_void>, jit_permission: JitPermission) {
        *self.p().cast::<AssemblerBuffer>().m() = AssemblerBuffer::new();
        self.m().vptr = Ptr::new(rt::table!(TESTING_ASSEMBLER_BUFFER_VTABLE));
        self.reservation.construct();
        self.m().protection_reconfiguration_is_allowed = true;
        let page_size = allocate_page_size();
        let alloc_size = round_up_usize(requested, page_size as isize);
        let _cmp = cmp_ge_impl_i32(MAX_INT, alloc_size);
        rt::check!(_cmp, v8_fatal, c"kMaxInt >= alloc_size");
        {
            rt::object!(
                t = VirtualMemory::construct_with_page_allocator(
                    get_platform_page_allocator(),
                    alloc_size,
                    PageAllocatorAllocationHint::new().with_address(address),
                    page_size,
                    if matches!(jit_permission, JitPermission::NoJit) {
                        PageAllocatorPermission::NoAccess
                    } else {
                        PageAllocatorPermission::NoAccessWillJitLater
                    }
                )
            );
            self.reservation.assign_move(t);
        }
        check!(self.reservation.is_reserved(), c"reservation_.IsReserved()");
        self.make_writable();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestingAssemblerBufferVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TESTING_ASSEMBLER_BUFFER_VTABLE));
        self.reservation.free();
        self.reservation.destroy();
        AssemblerBuffer::destroy(self);
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<u8> { Ptr::new(self.reservation.address() as *mut u8) }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.reservation.size() as i32 }

    #[inline]
    pub unsafe fn grow(&self, new_size: i32) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        fatal!(c"Cannot grow TestingAssemblerBuffer")
    }

    #[inline]
    pub unsafe fn create_view(&self) -> unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>> {
        external_assembler_buffer(self.start().cast(), self.size())
    }

    #[inline]
    pub unsafe fn make_executable(&self) {
        // Flush the instruction cache as part of making the buffer executable.
        // Note: we do this before setting permissions to ReadExecute because on
        // some older ARM kernels there is a bug which causes an access error on
        // cache flush instructions to trigger access error on non-writable memory.
        // See https://bugs.chromium.org/p/v8/issues/detail?id=8157
        flush_instruction_cache_void(self.start().cast(), self.size() as usize);
        if self.protection_reconfiguration_is_allowed {
            let result = set_permissions_void(
                get_platform_page_allocator(),
                self.start().cast(),
                self.size() as usize,
                PageAllocatorPermission::ReadExecute,
            );
            check!(result, c"result");
        }
    }

    #[inline]
    pub unsafe fn make_writable(&self) {
        if self.protection_reconfiguration_is_allowed {
            let result = set_permissions_void(
                get_platform_page_allocator(),
                self.start().cast(),
                self.size() as usize,
                PageAllocatorPermission::ReadWrite,
            );
            check!(result, c"result");
        }
    }

    #[inline]
    pub unsafe fn make_writable_and_executable(&self) {
        let result = set_permissions_void(
            get_platform_page_allocator(),
            self.start().cast(),
            self.size() as usize,
            PageAllocatorPermission::ReadWriteExecute,
        );
        check!(result, c"result");
        // Once buffer protection is set to RWX it might not be allowed to be
        // changed anymore.
        self.m().protection_reconfiguration_is_allowed = !false && !false && self.protection_reconfiguration_is_allowed;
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
        type_info: ptr::null(),
        slots: TestingAssemblerBufferVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            start: |p0| unsafe { (*p0).start().raw() },
            size: |p0| unsafe { (*p0).size() },
            grow: |p0, p1| unsafe { (*p0).grow(p1) },
        },
    },));

/// This scope class is mostly necesasry for arm64 tests running on Apple Silicon
/// (M1) which prohibits reconfiguration of page permissions for RWX pages.
/// Instead of altering the page permissions one must flip the X-W state by
/// calling pthread_jit_write_protect_np() function.
/// See RwxMemoryWriteScope for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBufferWriteScope {
    pub rwx_write_scope: RwxMemoryWriteScopeForTesting,
    pub buffer: Ptr<TestingAssemblerBuffer>,
}

impl AssemblerBufferWriteScope {
    #[inline]
    pub unsafe fn construct(&self, buffer: Ptr<TestingAssemblerBuffer>) {
        self.rwx_write_scope.construct();
        self.m().buffer = buffer;
        self.buffer.make_writable();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.buffer.make_executable();
        self.rwx_write_scope.destroy();
    }
}

impl rt::Destroy for AssemblerBufferWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerBufferWriteScope) { AssemblerBufferWriteScope::destroy(&*this) }
}

#[inline]
pub unsafe fn allocate_assembler_buffer(
    requested: usize,
    address: Ptr<rt::c_void>,
    jit_permission: JitPermission,
) -> unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>> {
    make_unique_testing_assembler_buffer(requested, address, jit_permission)
}
