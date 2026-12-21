// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/code-memory-access-inl.h, src/common/code-memory-access.cc, src/common/code-memory-access.h
// What libv8.so has in another form than src/common/code_memory_access.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, ThreadIsolatedAllocatorVtable};
use crate::lib::memory::{AllocateWithN, Deallocate_2};

impl StlAllocator<TreeNodeJitAllocation> {
    #[inline]
    pub unsafe fn allocate(&self, n: usize) -> Ptr<TreeNodeJitAllocation> {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            Ptr::new(((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).allocate)(
                object.raw(),
                n.wrapping_mul(size_of::<TreeNodeJitAllocation>()),
            ))
            .cast()
        } else {
            rt::operator_new(n.wrapping_mul(size_of::<TreeNodeJitAllocation>())).cast()
        }
    }

    #[inline]
    pub unsafe fn deallocate(&self, ptr: Ptr<TreeNodeJitAllocation>, n: usize) {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            ((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).free)(object.raw(), ptr.raw() as *mut rt::c_void);
        } else {
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }
}

impl StlAllocator<TreeNodeJitPage> {
    #[inline]
    pub unsafe fn allocate(&self, n: usize) -> Ptr<TreeNodeJitPage> {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            Ptr::new(((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).allocate)(
                object.raw(),
                n.wrapping_mul(size_of::<TreeNodeJitPage>()),
            ))
            .cast()
        } else {
            rt::operator_new(n.wrapping_mul(size_of::<TreeNodeJitPage>())).cast()
        }
    }

    #[inline]
    pub unsafe fn deallocate(&self, ptr: Ptr<TreeNodeJitPage>, n: usize) {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            ((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).free)(object.raw(), ptr.raw() as *mut rt::c_void);
        } else {
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }
}

rt::forward!(StlAllocator<TreeNodeJitAllocation> as AllocateWithN<JitAllocation>: allocate(&self, n: usize) -> Ptr<TreeNodeJitAllocation> = Self::allocate);

rt::forward!(StlAllocator<TreeNodeJitPage> as AllocateWithN<Ptr<JitPage>>: allocate(&self, n: usize) -> Ptr<TreeNodeJitPage> = Self::allocate);

rt::forward!(StlAllocator<TreeNodeJitAllocation> as Deallocate_2<JitAllocation>: deallocate(&self, ptr: Ptr<TreeNodeJitAllocation>, n: usize) = Self::deallocate);

rt::forward!(StlAllocator<TreeNodeJitPage> as Deallocate_2<Ptr<JitPage>>: deallocate(&self, ptr: Ptr<TreeNodeJitPage>, n: usize) = Self::deallocate);

impl ThreadIsolation {
    /// Allocate and construct C++ objects using memory backed by the
    /// ThreadIsolated allocator.
    pub unsafe fn construct_new_usize(ptr: Ptr<Ptr<MapJitPage>>) {
        if Self::enabled() {
            let object = TRUSTED_DATA.allocator;
            *ptr.m() = Ptr::new(((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).allocate)(
                object.raw(),
                size_of::<MapJitPage>(),
            ))
            .cast();
            if (*ptr).is_null() {
                return;
            }
            (*ptr).construct();
        } else {
            let p = rt::operator_new(size_of::<MapJitPage>()).cast::<MapJitPage>();
            p.construct();
            *ptr.m() = p;
        }
    }

    pub unsafe fn construct_new_mutex(ptr: Ptr<Ptr<Mutex>>) {
        if Self::enabled() {
            let object = TRUSTED_DATA.allocator;
            *ptr.m() = Ptr::new(((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).allocate)(
                object.raw(),
                size_of::<Mutex>(),
            ))
            .cast();
            if (*ptr).is_null() {
                return;
            }
            (*ptr).construct();
        } else {
            let p = rt::operator_new(size_of::<Mutex>()).cast::<Mutex>();
            p.construct();
            *ptr.m() = p;
        }
    }

    pub unsafe fn construct_new_jit_page(ptr: Ptr<Ptr<JitPage>>, args: Ptr<usize>) {
        if Self::enabled() {
            let object = TRUSTED_DATA.allocator;
            *ptr.m() = Ptr::new(((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).allocate)(
                object.raw(),
                size_of::<JitPage>(),
            ))
            .cast();
            if (*ptr).is_null() {
                return;
            }
            (*ptr).construct(*args);
        } else {
            let p = rt::operator_new(size_of::<JitPage>()).cast::<JitPage>();
            p.construct(*args);
            *ptr.m() = p;
        }
    }

    pub unsafe fn delete_usize(ptr: Ptr<MapJitPage>) {
        if Self::enabled() {
            ptr.destroy_3::<StlAllocator<TreeNodeJitPage>>();
            let object = TRUSTED_DATA.allocator;
            ((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).free)(object.raw(), ptr.raw() as *mut rt::c_void);
        } else if !ptr.is_null() {
            ptr.destroy_3::<StlAllocator<TreeNodeJitPage>>();
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }

    pub unsafe fn delete_mutex(ptr: Ptr<Mutex>) {
        if Self::enabled() {
            ptr.destroy();
            let object = TRUSTED_DATA.allocator;
            ((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).free)(object.raw(), ptr.raw() as *mut rt::c_void);
        } else if !ptr.is_null() {
            ptr.destroy();
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }

    pub unsafe fn delete_jit_page(ptr: Ptr<JitPage>) {
        if Self::enabled() {
            ptr.destroy();
            let object = TRUSTED_DATA.allocator;
            ((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).free)(object.raw(), ptr.raw() as *mut rt::c_void);
        } else if !ptr.is_null() {
            ptr.destroy();
            rt::operator_delete(ptr.cast::<rt::c_void>());
        }
    }

    pub unsafe fn initialize(thread_isolated_allocator: Ptr<ThreadIsolatedAllocator>) {
        TRUSTED_DATA.p().m().initialized = true;
        let mut enable = !thread_isolated_allocator.is_null();
        if V8_FLAGS.jitless.to_value() {
            enable = V8_FLAGS.force_memory_protection_keys.to_value();
        }
        if !V8_FLAGS.memory_protection_keys.to_value() || !MemoryProtectionKey::has_memory_protection_key_apis() {
            enable = false;
        }
        if enable {
            TRUSTED_DATA.p().m().allocator = thread_isolated_allocator;
            let object = TRUSTED_DATA.allocator;
            TRUSTED_DATA.p().m().pkey = ((*object.cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).pkey)(object.raw());
            // We need to inform our MemoryProtectionKey class that there was an
            // externally-allocated pkey that we will be using. This is necessary for
            // signal handlers to have access to memory protected with this key. For
            // more details see https://crbug.com/416209124.
            MemoryProtectionKey::register_externally_allocated_key(TRUSTED_DATA.pkey);
        }
        {
            // We need to allocate the memory for jit page tracking even if we don't
            // enable the ThreadIsolation protections.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize thread isolation.".p()));
            Self::construct_new_mutex(TRUSTED_DATA.p().jit_pages_mutex.p());
            Self::construct_new_usize(TRUSTED_DATA.p().jit_pages.p());
        }
        rt::check!(
            !V8_FLAGS.force_memory_protection_keys.to_value() || enable,
            v8_fatal,
            c"v8_flags.force_memory_protection_keys implies enable"
        );
        if !enable {
            return;
        }
        // Check that our compile time assumed page size that we use for padding was
        // large enough.
        let object = get_platform_page_allocator();
        let _cmp = cmp_ge_impl_i32::<usize>(
            0x1000,
            ((*object.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(object.raw()),
        );
        rt::check!(_cmp, v8_fatal, c"0x1000 >= GetPlatformPageAllocator()->CommitPageSize()");
        // TODO(sroettger): make this immutable once there's OS support.
        let success = MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(TRUSTED_DATA.p().raw() as usize, size_of::<TrustedData>()),
            PagePermissions::Read,
            MemoryProtectionKey::DEFAULT_PROTECTION_KEY,
        );
        rt::check!(
            !V8_FLAGS.force_memory_protection_keys.to_value() || success,
            v8_fatal,
            c"v8_flags.force_memory_protection_keys implies success"
        );
    }
}
