// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/code-memory-access-inl.h, src/common/code-memory-access.cc, src/common/code-memory-access.h
// What libv8.so has in another form than src/common/code_memory_access.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, ThreadIsolatedAllocatorVtable};

impl StlAllocator<TreeNodeJitAllocation> {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut TreeNodeJitAllocation {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            ((**(object as *const *const ThreadIsolatedAllocatorVtable)).allocate)(
                object,
                n.wrapping_mul(size_of::<TreeNodeJitAllocation>()),
            ) as *mut TreeNodeJitAllocation
        } else {
            rt::operator_new(n.wrapping_mul(size_of::<TreeNodeJitAllocation>())) as *mut TreeNodeJitAllocation
        }
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, ptr: *mut TreeNodeJitAllocation, n: usize) {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            ((**(object as *const *const ThreadIsolatedAllocatorVtable)).free)(object, ptr as *mut rt::c_void);
        } else {
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }
}

impl StlAllocator<TreeNodeJitPage> {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut TreeNodeJitPage {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            ((**(object as *const *const ThreadIsolatedAllocatorVtable)).allocate)(
                object,
                n.wrapping_mul(size_of::<TreeNodeJitPage>()),
            ) as *mut TreeNodeJitPage
        } else {
            rt::operator_new(n.wrapping_mul(size_of::<TreeNodeJitPage>())) as *mut TreeNodeJitPage
        }
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, ptr: *mut TreeNodeJitPage, n: usize) {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            ((**(object as *const *const ThreadIsolatedAllocatorVtable)).free)(object, ptr as *mut rt::c_void);
        } else {
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }
}

rt::forward!(StlAllocator<TreeNodeJitAllocation> as Allocate<TreeNodeJitAllocation>: allocate(this: *mut Self, n: usize) -> *mut TreeNodeJitAllocation = StlAllocator::<TreeNodeJitAllocation>::allocate);

rt::forward!(StlAllocator<TreeNodeJitPage> as Allocate<TreeNodeJitPage>: allocate(this: *mut Self, n: usize) -> *mut TreeNodeJitPage = StlAllocator::<TreeNodeJitPage>::allocate);

rt::forward!(StlAllocator<TreeNodeJitAllocation> as Deallocate<TreeNodeJitAllocation>: deallocate(this: *mut Self, ptr: *mut TreeNodeJitAllocation, n: usize) = StlAllocator::<TreeNodeJitAllocation>::deallocate);

rt::forward!(StlAllocator<TreeNodeJitPage> as Deallocate<TreeNodeJitPage>: deallocate(this: *mut Self, ptr: *mut TreeNodeJitPage, n: usize) = StlAllocator::<TreeNodeJitPage>::deallocate);

impl ThreadIsolation {
    /// Allocate and construct C++ objects using memory backed by the
    /// ThreadIsolated allocator.
    pub unsafe fn construct_new(ptr: *mut *mut MapJitPage) {
        if Self::enabled() {
            let object = TRUSTED_DATA.allocator;
            *ptr =
                ((**(object as *const *const ThreadIsolatedAllocatorVtable)).allocate)(object, size_of::<MapJitPage>())
                    as *mut MapJitPage;
            if (*ptr).is_null() {
                return;
            }
            MapJitPage::construct(*ptr);
        } else {
            let p = rt::operator_new(size_of::<MapJitPage>()) as *mut MapJitPage;
            MapJitPage::construct(p);
            *ptr = p;
        }
    }

    pub unsafe fn construct_new_mutex(ptr: *mut *mut Mutex) {
        if Self::enabled() {
            let object = TRUSTED_DATA.allocator;
            *ptr = ((**(object as *const *const ThreadIsolatedAllocatorVtable)).allocate)(object, size_of::<Mutex>())
                as *mut Mutex;
            if (*ptr).is_null() {
                return;
            }
            Mutex::construct(*ptr);
        } else {
            let p = rt::operator_new(size_of::<Mutex>()) as *mut Mutex;
            Mutex::construct(p);
            *ptr = p;
        }
    }

    pub unsafe fn construct_new_jit_page(ptr: *mut *mut JitPage, args: *mut usize) {
        if Self::enabled() {
            let object = TRUSTED_DATA.allocator;
            *ptr = ((**(object as *const *const ThreadIsolatedAllocatorVtable)).allocate)(object, size_of::<JitPage>())
                as *mut JitPage;
            if (*ptr).is_null() {
                return;
            }
            JitPage::construct(*ptr, *args);
        } else {
            let p = rt::operator_new(size_of::<JitPage>()) as *mut JitPage;
            JitPage::construct(p, *args);
            *ptr = p;
        }
    }

    pub unsafe fn delete_usize(ptr: *mut MapJitPage) {
        if Self::enabled() {
            MapJitPage::destroy_2::<StlAllocator<TreeNodeJitPage>>(ptr);
            let object = TRUSTED_DATA.allocator;
            ((**(object as *const *const ThreadIsolatedAllocatorVtable)).free)(object, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            MapJitPage::destroy_2::<StlAllocator<TreeNodeJitPage>>(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    pub unsafe fn delete(ptr: *mut Mutex) {
        if Self::enabled() {
            Mutex::destroy(ptr);
            let object = TRUSTED_DATA.allocator;
            ((**(object as *const *const ThreadIsolatedAllocatorVtable)).free)(object, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            Mutex::destroy(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    pub unsafe fn delete_jit_page(ptr: *mut JitPage) {
        if Self::enabled() {
            JitPage::destroy(ptr);
            let object = TRUSTED_DATA.allocator;
            ((**(object as *const *const ThreadIsolatedAllocatorVtable)).free)(object, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            JitPage::destroy(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    pub unsafe fn initialize(thread_isolated_allocator: *mut ThreadIsolatedAllocator) {
        (*TRUSTED_DATA.p()).initialized = true;
        let mut enable = !thread_isolated_allocator.is_null();
        if V8_FLAGS.jitless.to_bool() {
            enable = V8_FLAGS.force_memory_protection_keys.to_bool();
        }
        if !V8_FLAGS.memory_protection_keys.to_bool() || !MemoryProtectionKey::has_memory_protection_key_apis() {
            enable = false;
        }
        if enable {
            (*TRUSTED_DATA.p()).allocator = thread_isolated_allocator;
            let object = TRUSTED_DATA.allocator as *const ThreadIsolatedAllocator;
            (*TRUSTED_DATA.p()).pkey = ((**(object as *const *const ThreadIsolatedAllocatorVtable)).pkey)(object);
            // We need to inform our MemoryProtectionKey class that there was an
            // externally-allocated pkey that we will be using. This is necessary for
            // signal handlers to have access to memory protected with this key. For
            // more details see https://crbug.com/416209124.
            MemoryProtectionKey::register_externally_allocated_key(TRUSTED_DATA.pkey);
        }
        {
            // We need to allocate the memory for jit page tracking even if we don't
            // enable the ThreadIsolation protections.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize thread isolation.".as_ptr()));
            Self::construct_new_mutex(&raw mut (*TRUSTED_DATA.p()).jit_pages_mutex);
            Self::construct_new(&raw mut (*TRUSTED_DATA.p()).jit_pages);
        }
        rt::check!(
            !V8_FLAGS.force_memory_protection_keys.to_bool() || enable,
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
            ((**(object as *const *const PageAllocatorVtable)).commit_page_size)(object),
        );
        rt::check!(_cmp, v8_fatal, c"0x1000 >= GetPlatformPageAllocator()->CommitPageSize()");
        // TODO(sroettger): make this immutable once there's OS support.
        let success = MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(TRUSTED_DATA.p() as usize, size_of::<TrustedData>()),
            PagePermissions::Read,
            MemoryProtectionKey::DEFAULT_PROTECTION_KEY,
        );
        rt::check!(
            !V8_FLAGS.force_memory_protection_keys.to_bool() || success,
            v8_fatal,
            c"v8_flags.force_memory_protection_keys implies success"
        );
    }

    pub unsafe fn tear_down() {
        check!(Self::initialized(), c"initialized()");
        if Self::enabled() {
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(TRUSTED_DATA.p() as usize, size_of::<TrustedData>()), PagePermissions::ReadWrite, MemoryProtectionKey::DEFAULT_PROTECTION_KEY), c"base::MemoryProtectionKey::SetPermissionsAndKey( {reinterpret_cast<Address>(&trusted_data_), sizeof(trusted_data_)}, PagePermissions::kReadWrite, base::MemoryProtectionKey::kDefaultProtectionKey)");
        }
        check_not_null!(TRUSTED_DATA.jit_pages, c"(trusted_data_.jit_pages_) != nullptr");
        check!(MapJitPage::empty(TRUSTED_DATA.jit_pages), c"trusted_data_.jit_pages_->empty()");
        Self::delete_usize(TRUSTED_DATA.jit_pages);
        check_not_null!(TRUSTED_DATA.jit_pages_mutex, c"(trusted_data_.jit_pages_mutex_) != nullptr");
        Self::delete(TRUSTED_DATA.jit_pages_mutex);
    }

    /// The caller needs to hold a lock of the jit_pages_mutex
    pub unsafe fn try_lookup_jit_page_locked(ret: *mut OptionalJitPageReference, addr: usize, size: usize) {
        let end = addr.wrapping_add(size);
        check_gt_2!(end, addr, c"end > addr");
        // upper_bound gives us an iterator to the position after address.
        let mut it = MapJitPage::upper_bound_mut_usize_2(TRUSTED_DATA.jit_pages, &raw const addr);
        // The previous page should be the one we're looking for.
        if map::eq::<usize, *mut JitPage, TreeNodeJitPage>(it, MapJitPage::begin_mut(TRUSTED_DATA.jit_pages)) {
            *ret = OptionalJitPageReference::new();
            return;
        }
        MapIteratorJitPage::post_dec(&raw mut it, 0);
        rt::object!(
            jit_page = JitPageReference::construct(
                (*MapIteratorJitPage::arrow(&raw const it)).second,
                (*MapIteratorJitPage::arrow(&raw const it)).first
            )
        );
        // If the address is not in the range of the jit page, return.
        if JitPageReference::end(jit_page) <= addr {
            *ret = OptionalJitPageReference::new();
            return;
        }
        if JitPageReference::end(jit_page) >= end {
            *ret = OptionalJitPageReference::from_v(jit_page);
            return;
        }
        // It's possible that the allocation spans multiple pages, merge them.
        let to_delete_start = *MapIteratorJitPage::inc(&raw mut it);
        while JitPageReference::end(jit_page) < end
            && ne::<usize, *mut JitPage, TreeNodeJitPage>(it, MapJitPage::end_mut(TRUSTED_DATA.jit_pages))
        {
            {
                rt::object!(
                    next_page = JitPageReference::construct(
                        (*MapIteratorJitPage::arrow(&raw const it)).second,
                        (*MapIteratorJitPage::arrow(&raw const it)).first
                    )
                );
                check_eq_3!(
                    JitPageReference::address(next_page),
                    JitPageReference::end(jit_page),
                    c"next_page.Address() == jit_page.End()"
                );
                JitPageReference::merge(jit_page, next_page);
            }
            Self::delete_jit_page((*MapIteratorJitPage::arrow(&raw const it)).second);
            MapIteratorJitPage::post_inc(&raw mut it, 0);
        }
        MapJitPage::erase_with_l::<StlAllocator<TreeNodeJitPage>>(
            TRUSTED_DATA.jit_pages,
            MapConstIteratorJitPage::from___value_type_tree_iterator(to_delete_start),
            MapConstIteratorJitPage::from___value_type_tree_iterator(it),
        );
        if JitPageReference::end(jit_page) < end {
            *ret = OptionalJitPageReference::new();
            return;
        }
        *ret = OptionalJitPageReference::from_v(jit_page);
    }
}

impl ThreadIsolation {
    /// Unregister a JIT region that is about to be unmpapped.
    pub unsafe fn unregister_jit_page(address: usize, mut size: usize) {
        // TODO(sroettger): merge the write scopes higher up.
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Removing executable memory.".as_ptr()));
        let to_delete: *mut JitPage;
        {
            let _guard = rt::scoped(MutexGuard::new(TRUSTED_DATA.jit_pages_mutex));
            rt::object!(JitPageReference, jit_page = Self::lookup_jit_page_locked(address, size));
            // We're merging jit pages together, so potentially split them back up
            // if we're only freeing a subrange.

            let mut to_free_end = address.wrapping_add(size);
            let jit_page_end = JitPageReference::address(jit_page).wrapping_add(JitPageReference::size(jit_page));
            if to_free_end < jit_page_end {
                // There's a tail after the page that we release. Shrink the page and
                // add the tail to the map.
                let mut tail_size = jit_page_end.wrapping_sub(to_free_end);
                let mut tail = std::ptr::null_mut::<JitPage>();
                Self::construct_new_jit_page(&raw mut tail, &raw mut tail_size);
                JitPageReference::shrink(jit_page, tail);
                MapJitPage::emplace::<*mut usize, *mut *mut JitPage, TreeNodeJitPage, *mut usize, *mut *mut JitPage, ()>(
                    TRUSTED_DATA.jit_pages,
                    &raw mut to_free_end,
                    &raw mut tail,
                );
            }
            if address == JitPageReference::address(jit_page) {
                // We remove the start of the region, just remove it from the map.
                to_delete = JitPageReference::jit_page(jit_page);
                MapJitPage::erase_k_2::<StlAllocator<TreeNodeJitPage>>(TRUSTED_DATA.jit_pages, &raw const address);
            } else {
                // Otherwise, we need to shrink the region.
                let mut tail = std::ptr::null_mut::<JitPage>();
                Self::construct_new_jit_page(&raw mut tail, &raw mut size);
                JitPageReference::shrink(jit_page, tail);
                to_delete = tail;
            }
        }
        Self::delete_jit_page(to_delete);
    }
}
