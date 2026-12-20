// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/assembler-tester.h

use crate::include::v8_platform::{PageAllocator, PageAllocator_AllocationHint};
use crate::lib::__memory::unique_ptr::{unique_ptr_AssemblerBuffer, unique_ptr_TestingAssemblerBuffer};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp_usize;
use crate::src::codegen::assembler::{AssemblerBuffer, ExternalAssemblerBuffer};
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::common::code_memory_access::RwxMemoryWriteScopeForTesting;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::base::logging::CmpGEImpl_i32_usize;
use crate::src::utils::allocation::{
    AllocatePageSize, GetPlatformPageAllocator, JitPermission, SetPermissions_void_ptr, VirtualMemory, jit_permission,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_TestingAssemblerBuffer_0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingAssemblerBuffer {
    pub base: AssemblerBuffer,
    pub reservation_: VirtualMemory,
    pub protection_reconfiguration_is_allowed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingAssemblerBuffer_vtable {
    pub destroy: unsafe fn(*mut TestingAssemblerBuffer),
    pub delete: unsafe fn(*mut TestingAssemblerBuffer),
    pub start: unsafe fn(*const TestingAssemblerBuffer) -> *mut u8,
    pub size: unsafe fn(*const TestingAssemblerBuffer) -> i32,
    pub Grow: unsafe fn(*mut TestingAssemblerBuffer, i32) -> unique_ptr_AssemblerBuffer,
}

pub static TestingAssemblerBuffer_VTABLE: rt::Const<(rt::VTable<TestingAssemblerBuffer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestingAssemblerBuffer_vtable {
            destroy: TestingAssemblerBuffer::dtor,
            delete: |p0| unsafe {
                TestingAssemblerBuffer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            start: TestingAssemblerBuffer::start,
            size: TestingAssemblerBuffer::size,
            Grow: TestingAssemblerBuffer::Grow,
        },
    },));

impl TestingAssemblerBuffer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, requested: usize, address: *mut rt::c_void, jit_permission: JitPermission) {
        *(this as *mut AssemblerBuffer) = AssemblerBuffer::new();
        (*this).base.vptr = &raw const TestingAssemblerBuffer_VTABLE.0.0.slots as *const rt::Table;
        VirtualMemory::ctor(&raw mut (*this).reservation_);
        (*this).protection_reconfiguration_is_allowed_ = true;
        let page_size = AllocatePageSize();
        let alloc_size = RoundUp_usize(requested, page_size as isize);
        let _cmp = CmpGEImpl_i32_usize(kMaxInt, alloc_size);
        rt::check!(_cmp, V8_Fatal, c"kMaxInt >= alloc_size");
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_PageAllocator_ptr(
                t_1.p(),
                GetPlatformPageAllocator(),
                alloc_size,
                PageAllocator_AllocationHint::new().WithAddress(address),
                page_size,
                if jit_permission == jit_permission::kNoJit {
                    PageAllocator::kNoAccess
                } else {
                    PageAllocator::kNoAccessWillJitLater
                },
            );
            VirtualMemory::op_assign(&raw mut (*this).reservation_, t_1.live());
        }
        rt::check!(VirtualMemory::IsReserved(&raw const (*this).reservation_), V8_Fatal, c"reservation_.IsReserved()");
        Self::MakeWritable(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestingAssemblerBuffer_VTABLE.0.0.slots as *const rt::Table;
        VirtualMemory::Free(&raw mut (*this).reservation_);
        VirtualMemory::dtor(&raw mut (*this).reservation_);
        AssemblerBuffer::dtor(this as *mut AssemblerBuffer);
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *mut u8 {
        VirtualMemory::address(&raw const (*this).reservation_) as *mut u8
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { VirtualMemory::size(&raw const (*this).reservation_) as i32 }

    #[inline]
    pub unsafe fn Grow(this: *mut Self, new_size: i32) -> unique_ptr_AssemblerBuffer {
        rt::fatal!(V8_Fatal, c"Cannot grow TestingAssemblerBuffer")
    }

    #[inline]
    pub unsafe fn CreateView(this: *const Self) -> unique_ptr_AssemblerBuffer {
        ExternalAssemblerBuffer(Self::start(this) as *mut rt::c_void, Self::size(this))
    }

    #[inline]
    pub unsafe fn MakeExecutable(this: *mut Self) {
        // Flush the instruction cache as part of making the buffer executable.
        // Note: we do this before setting permissions to ReadExecute because on
        // some older ARM kernels there is a bug which causes an access error on
        // cache flush instructions to trigger access error on non-writable memory.
        // See https://bugs.chromium.org/p/v8/issues/detail?id=8157
        FlushInstructionCache_void_ptr(Self::start(this) as *mut rt::c_void, Self::size(this) as usize);
        if (*this).protection_reconfiguration_is_allowed_ {
            let result = SetPermissions_void_ptr(
                GetPlatformPageAllocator(),
                Self::start(this) as *mut rt::c_void,
                Self::size(this) as usize,
                PageAllocator::kReadExecute,
            );
            rt::check!(result, V8_Fatal, c"result");
        }
    }

    #[inline]
    pub unsafe fn MakeWritable(this: *mut Self) {
        if (*this).protection_reconfiguration_is_allowed_ {
            let result = SetPermissions_void_ptr(
                GetPlatformPageAllocator(),
                Self::start(this) as *mut rt::c_void,
                Self::size(this) as usize,
                PageAllocator::kReadWrite,
            );
            rt::check!(result, V8_Fatal, c"result");
        }
    }

    #[inline]
    pub unsafe fn MakeWritableAndExecutable(this: *mut Self) {
        let result = SetPermissions_void_ptr(
            GetPlatformPageAllocator(),
            Self::start(this) as *mut rt::c_void,
            Self::size(this) as usize,
            PageAllocator::kReadWriteExecute,
        );
        rt::check!(result, V8_Fatal, c"result");
        // Once buffer protection is set to RWX it might not be allowed to be
        // changed anymore.
        (*this).protection_reconfiguration_is_allowed_ = (*this).protection_reconfiguration_is_allowed_;
    }
}

/// This scope class is mostly necesasry for arm64 tests running on Apple Silicon
/// (M1) which prohibits reconfiguration of page permissions for RWX pages.
/// Instead of altering the page permissions one must flip the X-W state by
/// calling pthread_jit_write_protect_np() function.
/// See RwxMemoryWriteScope for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerBufferWriteScope {
    pub rwx_write_scope_: RwxMemoryWriteScopeForTesting,
    pub buffer_: *mut TestingAssemblerBuffer,
}

impl rt::Destroy for AssemblerBufferWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssemblerBufferWriteScope) { AssemblerBufferWriteScope::dtor(this) }
}

impl AssemblerBufferWriteScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, buffer: *mut TestingAssemblerBuffer) {
        RwxMemoryWriteScopeForTesting::ctor(&raw mut (*this).rwx_write_scope_);
        (*this).buffer_ = buffer;
        TestingAssemblerBuffer::MakeWritable((*this).buffer_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestingAssemblerBuffer::MakeExecutable((*this).buffer_);
        RwxMemoryWriteScopeForTesting::dtor(&raw mut (*this).rwx_write_scope_);
    }
}

#[inline]
pub unsafe fn AllocateAssemblerBuffer(
    requested: usize,
    address: *mut rt::c_void,
    jit_permission: JitPermission,
) -> unique_ptr_TestingAssemblerBuffer {
    make_unique_TestingAssemblerBuffer_0(requested, address, jit_permission)
}
